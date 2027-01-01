//! Personal stories are independent of Notes and of the combat journals.
use crate::{App,Msg,companions::{rows,val},store::Result,session};
use iced::{Task,widget::{scrollable,text_editor}};
use serde_json::{json,Value};
use chrono::{NaiveDate,Datelike,Utc};

#[derive(Debug,Clone)]
pub enum Action {
    New, FromSession(String), Open(String), Back, Edit, Cancel, Save,
    Ask(bool), Delete, Star(String), Field(&'static str,String), Write(text_editor::Action),
    Photo, RemovePhoto, ShowPhoto(usize), Cover,
    Tab(usize), Query(String), Collection(String), Favorites, Month(i32), Day(String), Page(usize),
    Recap(String), Viewer(bool), Latest,
    Manage(bool), Rename(String), ApplyName, AskUngroup(bool), Ungroup,
}

#[derive(Default)]
pub struct State {
    pub viewer:bool, pub managing:bool, pub rename:String, pub ungroup:bool,
    pub draft:Option<Value>,pub story:text_editor::Content,pub detail:Option<String>,
    pub tab:usize,pub q:String,pub collection:String,pub favorites:bool,pub month:Option<NaiveDate>,
    pub day:String,pub offset:usize,pub photo:usize,pub deleting:bool,
    pub cache:std::cell::RefCell<std::collections::VecDeque<(u64,iced::widget::image::Handle)>>,
}

pub fn collections(d:&Value)->std::collections::BTreeMap<String,usize>{
    let mut names=std::collections::BTreeMap::new();
    for e in rows(d,"adventures"){
        let name=val(e,"category");
        if !name.is_empty(){*names.entry(name.to_owned()).or_default()+=1;}
    }
    names
}
pub fn latest(d:&Value)->Option<&Value>{
    rows(d,"adventures").iter().min_by_key(|e|std::cmp::Reverse(val(e,"date")))
}
pub fn date(d:&Value,stamp:&str)->NaiveDate{
    let now=chrono::DateTime::parse_from_rfc3339(stamp).map(|t|t.with_timezone(&Utc)).unwrap_or_else(|_|Utc::now());
    crate::cycles::schedule(&d["settings"]).map(|(z,_)|now.with_timezone(&z).date_naive()).unwrap_or_else(|_|now.date_naive())
}
pub fn history(d:&Value)->&[Value]{rows(&d["playSessions"],"history")}
pub fn linked<'a>(d:&'a Value,e:&Value)->Option<&'a Value>{
    let key=val(e,"session");
    history(d).iter().find(|p|!key.is_empty() && p["finished"]==key)
}
pub fn from_session(d:&Value,p:&session::Plan)->Value{
    let [who,companion,build,player]=session::party(d,p);
    let steps=p.steps.iter().map(|a|json!({"title":a.title,"done":a.done,"skipped":a.skipped,
        "companion":a.kind=="Companion test","report":a.report})).collect::<Vec<_>>();
    json!({"session":p.finished,"date":date(d,&p.finished).to_string(),"title":p.name,"location":p.zone,
        "characterName":who,"companionName":companion,"buildName":player,"companionBuild":build,
        "notes":p.notes,"seconds":p.seconds,"gold":p.result,"activities":steps,"photos":[],"sessionPhoto":!p.photo.is_empty()})
}
// Move the original cover into the journal only if its source is removed.
pub fn detach(d:&mut Value,p:&Value){
    if val(p,"finished").is_empty() || val(p,"photo").is_empty(){return}
    if let Some(entries)=d["adventures"].as_array_mut(){
        for e in entries.iter_mut().filter(|e|e["session"]==p["finished"] && e["sessionPhoto"]==true){
            if let Some(photos)=e["photos"].as_array_mut(){
                photos.insert(0,p["photo"].clone());
                e["sessionPhoto"]=json!(false);
            }
        }
    }
}
pub fn photos<'a>(d:&'a Value,e:&'a Value)->Vec<&'a str>{
    linked(d,e).filter(|_|e["sessionPhoto"]==true).map(|p|val(p,"photo")).into_iter()
        .chain(rows(e,"photos").iter().filter_map(Value::as_str)).filter(|s|!s.is_empty()).collect()
}
pub fn matches(e:&Value,q:&str)->bool{
    ["title","notes","date","characterName","companionName","buildName","companionBuild","location","category"]
        .iter().any(|k|val(e,k).to_lowercase().contains(q)) ||
        rows(e,"activities").iter().any(|a|val(a,"title").to_lowercase().contains(q))
}
impl State {
    fn begin(&mut self,e:Value){
        self.photo=e["cover"].as_u64().unwrap_or(0) as usize;
        self.story=text_editor::Content::with_text(val(&e,"notes"));
        self.draft=Some(e);self.deleting=false;
    }
    pub fn month(&self,d:&Value)->NaiveDate{
        self.month.unwrap_or_else(||date(d,"")).with_day(1).unwrap()
    }
}
fn top()->Task<Msg>{
    scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START)
}
impl App{
    pub fn adventure_update(&mut self,a:Action)->Task<Msg>{
        if !self.store.native || self.store.blocked{return Task::none()}
        self.store.notice.clear();
        self.change_adventure(a).unwrap_or_else(|e|{self.store.notice=e;top()})
    }
    fn change_adventure(&mut self,a:Action)->Result<Task<Msg>>{
        use Action::*;
        let d=&self.reference.data;
        if matches!(a,Latest) && self.page==0 && !self.section_hidden(18){
            let id=latest(d).map(|e|val(e,"id").to_string());
            let nav=self.navigate(Msg::Page(18));
            self.adventures=State::default();
            return Ok(nav.chain(self.adventure_update(id.map(Open).unwrap_or(New))))
        }
        if let FromSession(key)=a{
            if self.page!=0 || key.is_empty() || self.section_hidden(18){return Ok(Task::none())}
            let p=history(d).iter().find(|p|p["finished"]==key).ok_or("Session unavailable.")?;
            let existing=rows(d,"adventures").iter().find(|e|e["session"]==key).map(|e|val(e,"id").to_owned());
            let entry=from_session(d,&serde_json::from_value(p.clone()).map_err(|_|"Could not read this session.")?);
            let nav=self.navigate(Msg::Page(18));
            self.adventures=State::default();
            if let Some(id)=existing{return Ok(nav.chain(self.adventure_update(Open(id))))}
            self.adventures.begin(entry);
            return Ok(nav.chain(top()))
        }
        if self.page!=18{return Ok(Task::none())}
        let st=&mut self.adventures;
        let entries=rows(d,"adventures");
        let current=||entries.iter().find(|e|e["id"].as_str()==st.detail.as_deref() && st.detail.is_some());
        if let Viewer(on)=a{
            st.viewer=on && (st.draft.is_some() || current().is_some());
            return Ok(Task::none())
        }
        if !matches!(a,Manage(_)|Rename(_)|ApplyName|AskUngroup(_)|Ungroup){
            st.managing=false;st.ungroup=false;
        }
        if let Some(e)=&mut st.draft{
            match a{
                Field(k,x)=>e[k]=json!(x),
                Write(edit)=>st.story.perform(edit),
                Photo=>{
                    if let Some(file)=rfd::FileDialog::new().add_filter("Screenshots",&["png","jpg","jpeg","webp"]).pick_file(){
                        let bytes=crate::data::bounded(&file,25<<20).map_err(|e|e.to_string())?;
                        let pic=crate::companions::banner::import(&bytes)?;
                        e["photos"].as_array_mut().ok_or("Invalid photo list.")?.push(json!(pic));
                        st.photo=photos(d,e).len()-1;
                        e["cover"]=json!(st.photo);
                    }
                }
                ShowPhoto(i)=>st.photo=i,
                Cover=>e["cover"]=json!(st.photo),
                RemovePhoto=>{
                    let n=photos(d,e).len();
                    if st.photo<n{
                        let linked=e["sessionPhoto"]==true && linked(d,e).is_some_and(|p|!val(p,"photo").is_empty());
                        if linked && st.photo==0{e["sessionPhoto"]=json!(false)}
                        else{e["photos"].as_array_mut().ok_or("Invalid photo list.")?.remove(st.photo-usize::from(linked));}
                        let cover=e["cover"].as_u64().unwrap_or(0) as usize;
                        e["cover"]=json!(if cover==st.photo{0}else if cover>st.photo{cover-1}else{cover});
                        st.photo=0;
                    }
                }
                Cancel=>{st.draft=None;st.story=Default::default();st.photo=0;return Ok(top())}
                Save=>{
                    if val(e,"title").trim().is_empty(){return Err("Give this adventure a title.".into())}
                    let day=val(e,"date").trim().parse::<NaiveDate>().map_err(|_|"Enter a valid date in YYYY-MM-DD format.")?;
                    let mut saved=e.clone();
                    for k in ["title","category","location","characterName","companionName"]{saved[k]=json!(val(e,k).trim())}
                    saved["notes"]=json!(st.story.lines().map(|l|l.to_string()).collect::<Vec<_>>().join("\n"));
                    saved["date"]=json!(day.to_string());
                    let mut next=d.clone();
                    if next["adventures"].is_null(){next["adventures"]=json!([])}
                    let list=next["adventures"].as_array_mut().ok_or("Invalid journal. Nothing was overwritten.")?;
                    let id=if let Some(id)=e["id"].as_str(){
                        *list.iter_mut().find(|x|x["id"]==id).ok_or("This entry no longer exists.")?=saved;
                        id.to_owned()
                    }else{
                        let id=format!("adventure-{}",Utc::now().to_rfc3339());
                        saved["id"]=json!(id);
                        list.insert(0,saved);
                        id
                    };
                    self.store.commit(&mut self.reference,next)?;
                    st.detail=Some(id);st.draft=None;st.story=Default::default();st.offset=0;
                    return Ok(top())
                }
                _=>{}
            }
            return Ok(Task::none())
        }
        match a{
            Manage(on)=>{
                st.rename=st.collection.clone();st.managing=on;st.ungroup=false;
            }
            Rename(name)=>{st.rename=name;return Ok(Task::none())}
            AskUngroup(on)=>st.ungroup=on,
            ApplyName|Ungroup if st.managing && !st.collection.is_empty()=>{
                let name=if matches!(a,Ungroup){
                    if !st.ungroup{return Ok(Task::none())}
                    String::new()
                }else{
                    let name=st.rename.trim();
                    if name.is_empty(){return Err("Enter a collection name.".into())}
                    if collections(d).keys().any(|n|n!=&st.collection && n.eq_ignore_ascii_case(name)){
                        return Err("That collection already exists. Choose a different name.".into())
                    }
                    name.to_string()
                };
                let mut next=d.clone();
                for e in next["adventures"].as_array_mut().ok_or("Journal unavailable.")?{
                    if e["category"]==st.collection{e["category"]=json!(name)}
                }
                self.store.commit(&mut self.reference,next)?;
                st.collection=name;st.offset=0;st.managing=false;st.ungroup=false;
            }
            New=>{
                let date=if st.day.is_empty(){date(d,"").to_string()}else{st.day.clone()};
                let who=rows(d,"characters").iter().find(|c|c["id"]==self.tasks.who).map(|c|val(c,"name")).unwrap_or("");
                st.begin(json!({"date":date,"characterName":who,"category":st.collection,"photos":[]}));
            }
            Edit=>st.begin(current().ok_or("Choose an entry first.")?.clone()),
            Open(id)=>{
                let e=entries.iter().find(|e|e["id"]==id).ok_or("Entry unavailable.")?;
                st.photo=e["cover"].as_u64().unwrap_or(0) as usize;st.detail=Some(id);st.deleting=false;
            }
            ShowPhoto(i)=>{st.photo=i;return Ok(Task::none())}
            Ask(on)=>st.deleting=on,
            Delete if st.deleting=>{
                let id=st.detail.as_ref().ok_or("Choose an entry first.")?;
                let mut next=d.clone();
                let i=entries.iter().position(|e|e["id"]==id.as_str()).ok_or("Entry unavailable.")?;
                let mut entry=next["adventures"].as_array_mut().ok_or("Invalid journal.")?.remove(i);
                if entry["sessionPhoto"]==true{
                    if let Some(photo)=photos(d,&entry).first().map(|s|s.to_string()){
                        entry["photos"].as_array_mut().ok_or("Invalid photos.")?.insert(0,json!(photo));
                    }
                    entry["sessionPhoto"]=json!(false);
                }
                crate::recovery::keep(&mut next,"adventures",i,entry)?;
                self.store.commit(&mut self.reference,next)?;
                st.detail=None;st.deleting=false;st.offset=0;st.cache.get_mut().clear();
            }
            Star(id)=>{
                let i=entries.iter().position(|e|e["id"]==id).ok_or("Entry unavailable.")?;
                let mut next=d.clone();next["adventures"][i]["star"]=json!(entries[i]["star"]!=true);
                self.store.commit(&mut self.reference,next)?;
                return Ok(Task::none())
            }
            Recap(key)=>{
                let i=history(d).iter().position(|p|p["finished"]==key).ok_or("The original recap was deleted.")?;
                if self.play.draft.is_some(){return Err("Finish the session plan edit first.".into())}
                let nav=self.navigate(Msg::Page(0));
                self.play.open=true;self.play.recap=Some(i);self.play.deleting=None;self.play.confirm=false;
                return Ok(nav.chain(top()))
            }
            Back=>{st.detail=None;st.deleting=false;}
            Tab(i)=>{st.tab=i;st.day.clear();st.collection.clear();st.offset=0;}
            Month(n)=>{
                let month=st.month(d);
                st.month=match n{0=>None,1=>month.checked_add_months(chrono::Months::new(1)),_=>month.checked_sub_months(chrono::Months::new(1))};
                st.day.clear();st.offset=0;
            }
            Day(day)=>{st.day=day;st.offset=0;}
            Collection(name)=>{st.collection=name;st.offset=0;}
            Query(q)=>{st.q=q;st.offset=0;return Ok(Task::none())}
            Favorites=>{st.favorites = !st.favorites;st.offset=0;}
            Page(i)=>st.offset=i,
            _=>{}
        }
        Ok(top())
    }
}
