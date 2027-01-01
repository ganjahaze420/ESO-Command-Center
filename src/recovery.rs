//! Keep deleted rows in the same atomic file as their originals. Backups
//! include retained data. Restoring one row never rolls back other edits.
use crate::{App,store::Result,companions::{val,rows}};
use chrono::{Utc,Duration};
use serde_json::{Value,json};

pub const BIN:&str="recentlyDeleted";
pub const HELP:&str="Restore from Settings → Recently Deleted for 30 days.";
pub fn now()->String{Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Nanos,true)}
pub fn valid(stamp:&str)->bool{
    chrono::DateTime::parse_from_rfc3339(stamp).is_ok_and(|t|t>Utc::now()-Duration::days(30))
}
pub fn prune(d:&mut Value){
    if let Some(bin)=d.get_mut(BIN).and_then(Value::as_array_mut){
        bin.retain(|r|valid(val(r,"deleted")));
    }
}
pub fn keep(d:&mut Value,kind:&str,index:usize,row:Value)->Result<()>{
    if d[BIN].is_null(){d[BIN]=json!([])}
    let bin=d[BIN].as_array_mut().ok_or("Cannot read Recently Deleted.")?;
    bin.insert(0,json!({"kind":kind,"index":index,"deleted":now(),"row":row}));
    Ok(())
}
pub fn name(kind:&str)->&'static str{
    match kind{
        "history"=>"Session","items"=>"Task or goal","achievements"=>"Achievement",
        "transactions"=>"Transaction","adventures"=>"Adventure","planner"=>"My Checklist",
        "characters"=>"Character","companions"=>"Companion","playerBuilds"=>"Player build",
        "companionBuild"=>"Companion build","playerTests"=>"Player report","companionTests"=>"Companion report",
        "notes"=>"Note","attachment"=>"Attachment",
        _=>"Unknown"
    }
}


// Retain only the deleted records and the specific pointers cleared by deletion.
// Never restore a complete old document over newer work.
const LOG:&str="nativeBuildRevisions";
pub fn group(before:&Value,after:&mut Value,kind:&str,owner:&str,index:usize)->Result<()>{
    let build=kind=="companionBuild";
    let parent=|d:&Value|rows(d,"companions").iter().position(|c|c["id"]==owner);
    let main=if build {
        &before["companions"][parent(before).ok_or("Missing companion.")?]["builds"][index]
    }else{&before[kind][index]};
    if !main.is_object(){return Err("Missing deleted record.".into())}
    let mut related=Vec::new();
    for key in ["playerBuilds","playerTests","companionTests","items","research"]{
        if key==kind || rows(before,key).len()==rows(after,key).len(){continue}
        // Deletion preserves order, including legacy records without IDs.
        let mut left=rows(after,key).iter().peekable();
        for (i,r) in rows(before,key).iter().enumerate(){
            if left.peek()==Some(&r){left.next();}
            else{related.push(json!({"kind":key,"index":i,"row":r}));}
        }
    }
    let mut refs=Vec::new();
    for key in ["characters","companions","companionTests"]{
        for (i,old) in rows(before,key).iter().enumerate(){
            let id=val(old,"id");
            let current=if rows(before,key).len()==rows(after,key).len(){rows(after,key).get(i)}
                else if id.is_empty(){None}else{rows(after,key).iter().find(|v|v["id"]==id)};
            let Some(cur)=current else{continue};
            let fields:&[&str]=if key=="companionTests"{&["playerBuildId","playerBuildSnapshot"]}else{&["activeBuildId"]};
            if fields.iter().any(|f|old[*f]!=cur[*f]){
                let mut was=json!({});let mut now=json!({});
                for f in fields{was[*f]=old[*f].clone();now[*f]=cur[*f].clone();}
                refs.push(json!({"kind":key,"id":old["id"],"index":i,"was":was,"now":now,"stamp":cur["updatedAt"]}));
            }
        }
    }
    let contains=|id:&str|match kind{
        "characters"=>related.iter().any(|r|r["kind"]=="playerBuilds" && r["row"]["id"]==id),
        "companions"=>rows(main,"builds").iter().any(|b|b["id"]==id),
        _=>main["id"]==id,
    };
    let versions=rows(before,LOG).iter().filter(|r|val(r,"owner")==owner && contains(val(&r["build"],"id"))).collect::<Vec<_>>();
    let mut pointers=json!({});
    for field in ["activePlayerBuildId","activeCompanionId"]{
        if before[field]!=after[field] && !val(before,field).is_empty(){
            pointers[field]=json!([before[field],after[field]]);
        }
    }
    keep(after,kind,index,main.clone())?;
    let entry=&mut after[BIN][0];
    entry["owner"]=json!(owner);
    entry["related"]=json!(related);
    entry["versions"]=json!(versions);
    entry["refs"]=json!(refs);
    entry["pointers"]=pointers;
    Ok(())
}

pub fn detached(d:&mut Value,key:&str,old:&Value,new:&Value)->Result<()>{
    for (i,file) in rows(old,"attachments").iter().enumerate(){
        if !rows(new,"attachments").iter().any(|a|a["id"]==file["id"]){
            keep(d,"attachment",i,json!({"id":old["id"],"title":file["name"],"attachments":[file]}))?;
            d[BIN][0]["source"]=json!(key);
        }
    }
    Ok(())
}

fn restore_group(d:&mut Value,item:&Value)->Result<()>{
    let kind=val(item,"kind");
    let row=&item["row"];
    let owner=val(item,"owner");
    if kind=="attachment"{
        let key=val(item,"source");
        if !matches!(key,"notes"|"playerTests"|"companionTests"){return Err("Unknown attachment type.".into())}
        let target=d[key].as_array_mut().and_then(|a|a.iter_mut().find(|v|v["id"]==row["id"]))
            .ok_or("Restore the original note or report first.")?;
        let file=rows(row,"attachments").first().ok_or("Attachment unavailable.")?;
        if target["attachments"].is_null(){target["attachments"]=json!([])}
        return insert(&mut target["attachments"],file,item,"id")
    }
    if kind=="companionBuild"{
        let c=d["companions"].as_array_mut().and_then(|a|a.iter_mut().find(|c|c["id"]==owner))
            .ok_or("Restore the companion first.")?;
        insert(&mut c["builds"],row,item,"id")?;
    }else{
        if kind=="playerBuilds" && !val(row,"characterId").is_empty() &&
            !rows(d,"characters").iter().any(|c|c["id"]==row["characterId"]){
            return Err("Restore the character first.".into())
        }
        restore(d,item)?;
    }
    for child in rows(item,"related"){
        if !matches!(val(child,"kind"),"playerBuilds"|"playerTests"|"companionTests"|"items"|"research"){
            return Err("Invalid linked record.".into())
        }
        restore(d,child)?
    }
    for v in rows(item,"versions"){
        if d[LOG].is_null(){d[LOG]=json!([])}
        d[LOG].as_array_mut().ok_or("Invalid build history.")?.push(v.clone());
    }
    for link in rows(item,"refs"){
        let k=val(link,"kind");
        if !matches!(k,"characters"|"companions"|"companionTests"){continue}
        let Some(list)=d[k].as_array_mut() else{continue};
        let id=val(link,"id");
        let target=if id.is_empty(){list.get_mut(link["index"].as_u64().unwrap_or(u64::MAX) as usize)}
            else{list.iter_mut().find(|r|r["id"]==id)};
        let Some(target)=target else{continue};
        let fields:&[&str]=if k=="companionTests"{&["playerBuildId","playerBuildSnapshot"]}else{&["activeBuildId"]};
        if target["id"]==link["id"] && target["updatedAt"]==link["stamp"] &&
            fields.iter().all(|f|target[*f]==link["now"][*f]){
            for field in fields{target[*field]=link["was"][*field].clone()}
        }
    }
    for key in ["activePlayerBuildId","activeCompanionId"]{
        let pair=&item["pointers"][key];
        if pair[0].is_string() && d[key]==pair[1]{d[key]=pair[0].clone()}
    }
    Ok(())
}

#[derive(Debug,Clone)]
pub enum Action{Select(String,bool),Cancel,Confirm}
fn restore(d:&mut Value,item:&Value)->Result<()>{
    let kind=val(item,"kind");
    let row=&item["row"];
    if !row.is_object(){return Err("This record is damaged.".into())}
    let (target,key)=match kind{
        "history"=>(&mut d["playSessions"]["history"],"finished"),
        "items"|"achievements"|"transactions"|"adventures"|"characters"|"companions"|"playerBuilds"|"playerTests"|"companionTests"|"research"|"notes"=>(&mut d[kind],"id"),
        _=>return Err("Unsupported record type.".into())
    };
    insert(target,row,item,key)
}
fn insert(target:&mut Value,row:&Value,item:&Value,key:&str)->Result<()>{
    if !row.is_object(){return Err("Invalid record.".into())}
    let kind=val(item,"kind");
    let list=target.as_array_mut().ok_or("Original list unavailable.")?;
    let id=val(row,key);
    if list.iter().any(|v|v==row || (!id.is_empty() && val(v,key)==id)
        || (kind=="adventures" && !val(row,"session").is_empty() && v["session"]==row["session"])){
        return Err("A record with this ID or session already exists. Nothing was overwritten.".into())
    }
    let at=(item["index"].as_u64().unwrap_or(0) as usize).min(list.len());
    list.insert(at,row.clone());
    Ok(())
}
impl App{
    pub fn expire_records(&mut self){
        if !self.store.native || self.store.blocked{return}
        if rows(&self.reference.data,BIN).iter().any(|e|!valid(val(e,"deleted"))){
            let mut next=self.reference.data.clone();
            prune(&mut next);
            if let Err(e)=self.store.commit(&mut self.reference,next){self.store.notice=e}
        }
        if self.planner.deleted.iter().any(|(t,_,_)|!valid(t)){
            if let Some(p)=&self.path{
                let mut next=self.planner.clone();
                next.deleted.retain(|(t,_,_)|valid(t));
                match next.save_checked(p,&self.planner){
                    Ok(())=>self.planner=next,
                    Err(e)=>self.store.notice=e.to_string(),
                }
            }
        }
    }
    pub fn recover_row(&mut self,a:Action)->Result<()>{
        if self.page!=13 || !self.store.native || self.store.blocked{return Ok(())}
        match a{
            Action::Select(key,purge)=>{self.recover=Some((key,purge));return Ok(())}
            Action::Cancel=>{self.recover=None;return Ok(())}
            Action::Confirm=>{}
        }
        let (key,purge)=self.recover.take().ok_or("Choose a record first.")?;
        if !valid(&key){return Err("The 30-day recovery period has ended.".into())}
        if let Some(i)=self.planner.deleted.iter().position(|(t,_,_)|t==&key){
            let mut next=self.planner.clone();
            let (_,at,entry)=next.deleted.remove(i);
            if !purge{next.tasks.insert(at.min(next.tasks.len()),entry)}
            next.save_checked(self.path.as_ref().ok_or("Checklist unavailable.")?,&self.planner)
                .map_err(|e|e.to_string())?;
            self.planner=next;
            self.remove=None;self.reminder=None;self.task_note=None;
        }else{
            let mut next=self.reference.data.clone();
            let bin=next[BIN].as_array_mut().ok_or("Recently Deleted unavailable.")?;
            let i=bin.iter().position(|v|v["deleted"]==key).ok_or("Record unavailable.")?;
            let saved=bin.remove(i);
            if !purge{
                crate::backup::verify_retained(self.store.path.parent().ok_or("Missing workspace.")?,&saved)?;
                restore_group(&mut next,&saved)?;
            }
            self.store.commit(&mut self.reference,next)?;
            if !purge{
                self.companions=crate::companions::State::load(&self.reference.data);
                self.player=Default::default();
                self.journal=Default::default();
            }
            self.play.recap=None;
            self.adventures.cache.get_mut().clear();
        }
        self.store.notice=if purge{"Removed from Recently Deleted."}else{"Record restored."}.into();
        Ok(())
    }
}
