//! Build history lives outside the build so test snapshots never recursively copy history.
use crate::{App,Msg,companions::{rows,val},journal,store::Result};
use serde_json::{json,Value};
use iced::{Task,widget::scrollable};
use std::collections::BTreeMap;

const LOG:&str="nativeBuildRevisions";
#[derive(Debug,Clone,Default,PartialEq)]
pub struct Key { pub owner:String, pub id:String }
impl Key {
    pub fn new(owner:&str,id:&str)->Self { Self{owner:owner.into(),id:id.into()} }
    pub fn companion(&self)->bool { !self.owner.is_empty() }
    fn builds<'a>(&self,d:&'a Value)->&'a [Value] {
        if self.companion() {
            rows(d,"companions").iter().find(|c|c["id"]==self.owner)
                .map(|c|rows(c,"builds")).unwrap_or_default()
        } else {rows(d,"playerBuilds")}
    }
    fn current<'a>(&self,d:&'a Value)->Option<&'a Value>{
        self.builds(d).iter().find(|b|b["id"]==self.id && !self.id.is_empty())
    }
    fn matches(&self,row:&Value)->bool {row["owner"]==self.owner && row["build"]["id"]==self.id}
}

fn comparable(b:&Value)->Value {
    let mut v=b.clone();
    if let Some(m)=v.as_object_mut(){
        for k in ["updatedAt","createdAt","characterName"] {m.remove(k);}
    }
    v
}

pub fn remember(d:&mut Value,owner:&str,old:&Value,new:&Value)->Result<()> {
    if comparable(old)==comparable(new) {return Ok(())}
    if d[LOG].is_null(){d[LOG]=json!([]);}
    let log=d[LOG].as_array_mut().ok_or("Invalid revision history. No changes saved.")?;
    log.push(json!({"owner":owner,"build":old,"savedUntil":chrono::Utc::now().to_rfc3339()}));
    Ok(())
}
pub fn forget_removed(d:&mut Value) {
    let Some(mut history)=d.get_mut(LOG).and_then(Value::as_array_mut).map(std::mem::take) else{return};
    history.retain(|r|Key::new(val(r,"owner"),val(&r["build"],"id")).current(d).is_some());
    if history.is_empty(){
        if let Some(map)=d.as_object_mut(){map.remove(LOG);}
    }else{d[LOG]=Value::Array(history);}
}

pub struct Revision<'a>{
    pub build:&'a Value,
    pub date:String,
    pub reports:Vec<(usize,&'a Value)>,
}
pub fn timeline<'a>(d:&'a Value,key:&Key)->Vec<Revision<'a>>{
    let Some(current)=key.current(d) else{return vec![]};
    let mut out=vec![];
    let date=|stamp:&str|crate::economy::local(stamp,crate::economy::timezone(d));
    for row in rows(d,LOG).iter().filter(|r|key.matches(r)){
        let b=&row["build"];
        let when=if val(b,"updatedAt").is_empty(){format!("Until {}",date(val(row,"savedUntil")))}
            else{date(val(b,"updatedAt"))};
        out.push(Revision{build:b,date:when,reports:vec![]});
    }
    out.push(Revision{build:current,date:date(val(current,"updatedAt")),reports:vec![]});
    for (i,t) in rows(d,journal::key(key.companion())).iter().enumerate(){
        let b=if key.companion(){
            if t["companionId"]!=key.owner {continue}
            &t["companionBuildSnapshot"]
        }else if t["playerBuildSnapshot"].is_object(){&t["playerBuildSnapshot"]}else{&t["buildSnapshot"]};
        if !b.is_object() || (b["id"]!=key.id && !(val(b,"id").is_empty() && t["buildId"]==key.id)) {continue}
        let mut snap=b.clone();
        snap["id"]=json!(key.id);
        let mut matched=out.iter().position(|r|r.build==&snap);
        if matched.is_none(){
            let mut candidates=out.iter().enumerate().filter(|(_,r)|{
                let mut original=comparable(r.build);
                if original["className"].is_null() && !key.companion() && snap["className"].is_string(){
                    original["className"]=snap["className"].clone();
                }
                original==comparable(&snap)
            });
            if let Some((n,_))=candidates.next(){
                matched=Some(n);
                for (m,r) in candidates {
                    if r.build["updatedAt"]==snap["updatedAt"]{matched=Some(m);break}
                }
            }
        }
        if let Some(n)=matched{out[n].reports.push((i,t));}
    }
    out
}

fn flatten(path:&str,x:&Value,map:&mut BTreeMap<String,String>){
    match x {
        Value::Array(items)=>for (i,v) in items.iter().enumerate(){
            let label=match path {
                "skills"=>format!("Skill {:02}",i+1),
                "armor"|"weapons" if !val(v,"slot").is_empty()=>format!("{path} · {}",val(v,"slot")),
                _=>format!("{path} {}",i+1),
            };
            flatten(&label,v,map)
        },
        Value::Object(obj)=>for (k,v) in obj {
            if matches!(k.as_str(),"id"|"updatedAt"|"createdAt"|"slot"){continue}
            let mut label=String::new();
            for ch in k.chars(){
                if ch.is_uppercase(){label.push(' ');}
                label.extend(ch.to_lowercase());
            }
            let next=if path.is_empty(){label}else{format!("{path} · {label}")};
            flatten(&next,v,map);
        },
        _=>{let x=journal::val(x);if !x.is_empty(){map.insert(path.into(),x);}}
    }
}
pub fn fields(a:&Value,b:&Value)->BTreeMap<String,[String;2]>{
    let mut all=BTreeMap::<String,[String;2]>::new();
    for (i,build) in [a,b].into_iter().enumerate(){
        let mut map=BTreeMap::new();
        flatten("",build,&mut map);
        for (k,v) in map {all.entry(k).or_default()[i]=v;}
    }
    all
}

#[derive(Default)]
pub struct State {
    pub key:Key,pub left:usize,pub right:usize,pub full:bool,pub confirm:bool,
}
#[derive(Clone,Debug)]
pub enum Action {
    Open(Key),Close,Pick(bool,usize),Full,Confirm(bool),Restore,Copy,Report(usize)
}

impl App {
    pub fn version_update(&mut self,action:Action)->Task<Msg>{
        use Action::*;
        let top=||scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START);
        if !self.store.native || !matches!(self.page,6|7){return Task::none()}
        self.store.notice.clear();
        match action{
            Open(key)=>{
                if key.companion()!=(self.page==6){return Task::none()}
                let n=timeline(&self.reference.data,&key).len();
                self.versions=Some(State{key,left:n.saturating_sub(2),right:n.saturating_sub(1),..Default::default()});
            }
            Close=>self.versions=None,
            _=>{
                let Some(st)=self.versions.as_mut() else{return Task::none()};
                match action {
                    Pick(left,i)=>{if left{st.left=i}else{st.right=i} st.confirm=false;}
                    Full=>st.full=!st.full,
                    Confirm(on)=>st.confirm=on,
                    Report(i)=>{
                        let c=st.key.companion();
                        let page=if c {15}else{8};
                        let nav=self.update(Msg::Page(page));
                        if self.page==page{return nav.chain(self.journal_update(journal::Action::Open(c,i)))}
                        return nav
                    }
                    Copy|Restore=>{
                        let copy=matches!(action,Copy);
                        if !copy && !st.confirm{return Task::none()}
                        let key=st.key.clone();
                        let index=st.left;
                        st.confirm=false;
                        match apply(self.reference.data.clone(),&key,index,copy){
                            Ok((data,id))=>{
                                if let Err(e)=self.store.commit(&mut self.reference,data){self.store.notice=e;return top()}
                                self.versions=None;
                                if !key.companion(){
                                    let _=self.player_update(crate::player::Action::View(id));
                                }else{
                                    self.companions.expanded=None;
                                }
                                self.store.notice=if copy{"Revision copied as an experimental build."}else{"Revision restored. Previous versions are still available."}.into();
                            }
                            Err(e)=>self.store.notice=e
                        }
                    }
                    _=>{}
                }
            }
        }
        top()
    }
}
fn apply(mut d:Value,key:&Key,index:usize,copy:bool)->Result<(Value,String)>{
    let mut chosen=timeline(&d,key).get(index).ok_or("Revision unavailable.")?.build.clone();
    let old=key.current(&d).ok_or("Build unavailable.")?.clone();
    let pos=key.builds(&d).iter().position(|x|x["id"]==key.id).ok_or("Missing build.")?;
    let now=chrono::Utc::now();
    if !key.companion() {
        for field in ["characterId","characterName"] {
            if let Some(x)=old.get(field){chosen[field]=x.clone();}
            else if let Some(map)=chosen.as_object_mut(){map.remove(field);}
        }
    }
    chosen["updatedAt"]=json!(now.to_rfc3339());
    if copy{
        chosen["id"]=json!(format!("copy_{}",now.timestamp_nanos_opt().unwrap_or_default()));
        chosen["name"]=json!(format!("{} (v{} copy)",val(&chosen,"name"),index+1));
        chosen["status"]=json!("Experimental");
    }else{
        if comparable(&old)==comparable(&chosen){return Err("This setup is already current.".into())}
        remember(&mut d,&key.owner,&old,&chosen)?;
    }
    let id=val(&chosen,"id").to_owned();
    let builds=if key.companion(){
        let i=rows(&d,"companions").iter().position(|c|c["id"]==key.owner).ok_or("Missing companion.")?;
        &mut d["companions"][i]["builds"]
    }else{&mut d["playerBuilds"]};
    let list=builds.as_array_mut().ok_or("Missing builds.")?;
    if copy{list.push(chosen)}else{list[pos]=chosen}
    Ok((d,id))
}
