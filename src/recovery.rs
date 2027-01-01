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
        _=>"Unknown"
    }
}

#[derive(Debug,Clone)]
pub enum Action{Select(String,bool),Cancel,Confirm}
fn restore(d:&mut Value,item:&Value)->Result<()>{
    let kind=val(item,"kind");
    let row=&item["row"];
    if !row.is_object(){return Err("This record is damaged.".into())}
    let (target,key)=match kind{
        "history"=>(&mut d["playSessions"]["history"],"finished"),
        "items"|"achievements"|"transactions"|"adventures"=>(&mut d[kind],"id"),
        _=>return Err("Unsupported record type.".into())
    };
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
            if !purge{restore(&mut next,&saved)?}
            self.store.commit(&mut self.reference,next)?;
            self.play.recap=None;
            self.adventures.cache.get_mut().clear();
        }
        self.store.notice=if purge{"Removed from Recently Deleted."}else{"Record restored."}.into();
        Ok(())
    }
}
