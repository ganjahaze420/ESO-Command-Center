// Searches the live workspace. Keep only IDs between searches and never index file bytes.
use super::*;
use iced::widget::column;
use crate::typography::{button_text as bt,label as txt};

const SETTINGS: &[(&str,&str)] = &[
 ("Appearance and window","theme color contrast text font size scaling interface compact exit quit remember position navigation shortcuts acceleration"),
 ("Server and schedule","time zone timezone daily weekly automatic reset hour server region"),
 ("Sounds and celebrations","audio volume mute motion animation intensity confetti tasks achievements economy goals"),
 ("Visible sections","hide hidden restore show sidebar navigation widgets dailies weeklies goals achievements notes journal crafting economy player builds companions"),
 ("Privacy","lock unlock password security protection"),
 ("Workspace","characters setup storage starter"),
 ("Backups and recovery","export import backup restore recovery encrypted history"),
 ("Task resets","daily weekly reset progress"),
 ("Remove local data","danger zone wipe delete erase reset uninstall scan unused attachments files"),
 ("Recently Deleted","trash recycle bin restore undo recover deleted tasks sessions adventures achievements transactions goals"),
];
const PAGE:usize=7;

#[derive(Debug,Clone,PartialEq)]
pub(crate) struct Key(usize,String,bool);
impl Key {
 fn collection(&self)->&'static str {
    match self.0 {11 if self.2=>"items",2..=4=>"items",8 if self.2=>"companionTests",p=>PAGES[p].1}
 }
 fn resolve<'a>(&self,app:&'a App)->Option<(usize,&'a Value)> {
    if self.1.is_empty(){return None}
    app.reference.rows(self.collection()).iter().enumerate().find(|(_,v)|v["id"]==self.1 && (self.0!=11 || !self.2 || tasks::economy(v)) && (!(2..=4).contains(&self.0)||v["type"]==PAGES[self.0].1))
 }
}
#[derive(Debug,Clone)]
pub(crate) enum Action {
    Open, Settings, Navigate, Query(String), Step(i32), PickPage(usize), Pick(usize), Activate, Clear, Close,
    Report(bool, String), Context(usize,String,bool), Menu, Run(usize),
}
#[derive(Default)]
pub(crate) struct State {
 pub open:bool, scope:bool, query:String, recent:Vec<Key>, hits:Vec<Hit>, at:usize,
 context:Option<Key>, direct:bool, hint:String, pub group:Option<usize>,
}
struct Hit { key:Key, title:String, setting:Option<usize> }

fn matches_record(v:&Value,q:&str)->bool{
 let has=|v:&Value|v.as_str().is_some_and(|t|t.to_lowercase().contains(q));
 for key in ["title","name","target","description","item","category","trait","kind","className","server","role","weapon","characterName","status","subtitle","account","craft","testType","notes","observations","tags","memo","date","source","reason","buildName","companionName","folder","location","set","priorities","strengths","limitations"]{
    if has(&v[key]) || v[key].as_array().is_some_and(|a|a.iter().any(has)){return true}
 }
 if v["amount"].is_number() && v["amount"].to_string().contains(q){return true}
 for key in ["subtasks","builds","skills","attachments","milestones"]{
    if v[key].as_array().is_some_and(|a|a.iter().any(|x|has(x)||["name","title","text","caption","weapon","role","notes"].iter().any(|k|has(&x[*k])))){return true}
 }
 if let Some(runs)=v["nativeDoc"].as_array(){
    let mut body=String::new();
    for r in runs {if let Some(t)=r[0].as_str(){body.push_str(t)}}
    body.to_lowercase().contains(q)
 }else{has(&v["content"])}
}
fn hit(k:Key,v:&Value)->Hit{
 let (title,detail)=describe(v);
 let mut name:String=title.chars().take(90).collect();
 if matches!(k.0,2..=5|9..=11) && !k.1.is_empty(){name.insert_str(0,"Edit  ·  ")}
 if matches!(k.0,8|15) { name.push_str(if k.2{" (companion)"}else{" (player)"}) }
 if !detail.is_empty(){name.push_str("   ·   ");name.extend(detail.chars().take(65))}
 Hit{key:k,title:name,setting:None}
}
fn focus()->Task<Msg>{text_input::focus(text_input::Id::new("workspace-find"))}
pub(super) fn control()->El<'static>{
 iced::widget::tooltip(crate::keys::button(row![txt("Search…").width(Fill),txt("Ctrl+Shift+F").size(12).style(appearance::paint(MUTED))].align_y(Alignment::Center))
    .width(Fill).padding([10,12]).style(|theme,status| {
        let p=appearance::palette(theme);
        button::Style { background:Some(p.bg.into()),text_color:p.ink,
            border:Border{color:if status==button::Status::Hovered {p.gold} else {p.map(EDGE)},width:1.,radius:9.into()},
            ..Default::default() }
    }).on_press(Msg::Find(Action::Open)),
 txt("Search records and settings. F6 opens navigation."),iced::widget::tooltip::Position::Bottom).style(container::rounded_box).into()
}
pub(super) fn context<'a>(body:impl Into<El<'a>>,page:usize,id:&str,other:bool)->El<'a>{
 if id.is_empty(){return body.into()}
 iced::widget::mouse_area(body).on_right_press(Msg::Find(Action::Context(page,id.into(),other))).into()
}
impl App {
 fn refresh_hits(&mut self){
    let q=self.finder.query.trim().to_lowercase();
    let mut hits=Vec::new();
    let mut recent=std::mem::take(&mut self.finder.recent);
    recent.retain(|k|k.resolve(self).is_some());
    if q.is_empty() && !self.finder.scope {
        for key in &recent {if let Some((_,v))=key.resolve(self){hits.push(hit(key.clone(),v))}}
    }
    self.finder.recent=recent;
    for p in (0..PAGES.len()).filter(|&p|p!=13).chain(std::iter::once(13)){
        let (title,kind)=PAGES[p];
        if p>=14 && !self.store.native {continue}
        if !self.finder.scope && title.to_lowercase().contains(&q) && (!q.is_empty() || !self.section_hidden(p)){
            hits.push(Hit{key:Key(p,String::new(),false),title:format!("Go to {title}"),setting:None});
        }
        if p==13 && (self.finder.scope||!q.is_empty()) && self.store.native {
            for (i,(name,terms)) in SETTINGS.iter().enumerate(){
                if name.to_lowercase().contains(&q)||terms.contains(&q){
                    hits.push(Hit{key:Key(13,String::new(),false),title:name.to_string(),setting:Some(i)});
                }
            }
        }
        if self.finder.scope || q.is_empty() || p==0 || p>=13 && p!=15 && p!=18 {continue}
        if p==1{
            for item in &self.planner.tasks{if item.title.to_lowercase().contains(&q)
                || item.notes.to_lowercase().contains(&q)
                || item.steps.iter().any(|s|s.title.to_lowercase().contains(&q)){
                hits.push(Hit{key:Key(1,String::new(),false),title:item.title.chars().take(90).collect(),setting:None});
            }}
            continue
        }
        if !self.store.native {continue}
        {
            let other=p==15;
            let key=Key(p,String::new(),other);
            for v in self.reference.rows(key.collection()){
                if (2..=4).contains(&p) && v["type"]!=kind {continue}
                if (p==18 && crate::adventures::matches(v,&q)) || (p!=18 && matches_record(v,&q)){
                    let gold=p==4 && tasks::economy(v);
                    hits.push(hit(Key(if gold{11}else{p},s(v,"id").into(),gold||other),v))
                }
            }
        }
    }
    self.finder.hits=hits;
    self.finder.at=0;
    self.finder.hint.clear();
 }
 pub(crate) fn track(&mut self,m:&Msg){
    let at=|p,other,i:usize|{let k=Key(p,String::new(),other);Key(p,s(&self.reference.data[k.collection()][i],"id").into(),other)};
    let k=match m{
        Msg::Player(player::Action::View(id)|player::Action::Edit(id))=>Key(7,id.clone(),false),
        Msg::Companion(companions::Action::Open(i))=>at(6,false,*i),
        Msg::Journal(journal::Action::Open(c,i))=>at(if *c {15}else{8},*c,*i),
        Msg::Adventure(crate::adventures::Action::Open(id))=>Key(18,id.clone(),false),
        Msg::Notes(notes::Msg::Select(i))=>at(12,false,*i),
        Msg::Edit(Some(id))=>Key(5,id.clone(),false),
        Msg::Tracker(tasks::Action::Edit(Some(id)))=>Key(self.page,id.clone(),self.page==11),
        Msg::Achievement(achievements::Action::Edit(Some(i)))=>at(10,false,*i),
        Msg::Economy(economy::Action::Edit(i))=>at(11,false,*i),
        Msg::Craft(crafting::Action::Edit(Some(i)))=>at(9,false,*i),
        _=>return
    };
    if k.resolve(self).is_some(){
        self.finder.recent.retain(|a|a!=&k);
        self.finder.recent.insert(0,k);
        self.finder.recent.truncate(10);
    }
 }
 fn commands(&self,k:&Key)->Vec<(&'static str,Msg)>{
    let Some((i,v))=k.resolve(self) else{return vec![]};
    let id=k.1.clone();
    match k.0 {
        11 if k.2=>vec![("Edit gold goal",Msg::Tracker(tasks::Action::Edit(Some(id))))],
        2..=4=>vec![("Edit task",Msg::Tracker(tasks::Action::Edit(Some(id.clone())))),(if v["pinned"]==true{"Unpin"}else{"Pin"},Msg::Tracker(tasks::Action::Pin(id)))],
        5=>vec![("Edit character",Msg::Edit(Some(id)))],
        6=>{
            use crate::companions::Action::*;
            let mut list=vec![("Open profile",Msg::Companion(Open(i))),(if v["favorite"]==true{"Unfavorite"}else{"Favorite"},Msg::Companion(Favorite(i)))];
            if i>0 {list.push(("Move up in manual order",Msg::Companion(Move(i,i-1))))}
            if i+1<self.reference.rows("companions").len(){list.push(("Move down in manual order",Msg::Companion(Move(i,i+1))))}
            list
        }
        7=>vec![("View build",Msg::Player(player::Action::View(id.clone()))),("Edit build",Msg::Player(player::Action::Edit(id)))],
        8|15=>vec![("Open test",Msg::Journal(journal::Action::Open(k.2,i)))],
        9=>vec![("Edit research",Msg::Craft(crafting::Action::Edit(Some(i))))],
        10=>vec![("Edit achievement",Msg::Achievement(achievements::Action::Edit(Some(i))))],
        11=>vec![("Edit entry",Msg::Economy(economy::Action::Edit(i)))],
        18=>vec![("Open adventure",Msg::Adventure(crate::adventures::Action::Open(id)))],
        12=>{
            let index=match &self.editor{
                Some(e)=>match e.find_note(&id){Some(j)=>j,None=>return vec![]},
                None=>i,
            };
            vec![("Open note",Msg::Notes(notes::Msg::Select(index)))]
        }
        _=>vec![]
    }
 }
 fn dismiss_find(&mut self){
    self.finder=State{recent:std::mem::take(&mut self.finder.recent),group:self.finder.group,..Default::default()};
 }
 pub(crate) fn find_action(&mut self,a:Action)->Task<Msg>{
    use Action::*;
    if let Context(p,ref id,c)=a {
        if self.finder.open {
            let k=Key(p,id.clone(),c);
            if k.resolve(self).is_some(){self.finder.context=Some(k);self.finder.at=0}
            return focus()
        }
    }
    if self.setup.is_some() || self.comp_drag.is_some() || self.dashboard_dragging.is_some() || self.dashboard_resize.is_some(){return Task::none()}
    match a{
        Open|Navigate|Settings|Query(_) |Context(..) if !self.finder.open || !matches!(a,Query(_))=>{
            self.finder.direct=matches!(a,Context(..));
            self.finder.open=true;
            self.finder.scope=matches!(a,Settings|Query(_));
            self.finder.query=if let Query(q)=&a{q.clone()}else{String::new()};
            self.finder.context=None;
            self.refresh_hits();
            if matches!(a,Navigate){self.finder.hits.retain(|h|h.key.1.is_empty())}
            if let Context(p,id,c)=a{
                let k=Key(p,id,c);
                if k.resolve(self).is_some(){self.finder.context=Some(k)}
            }
        }
        _ if !self.finder.open && !matches!(a, Report(..)) => return Task::none(),
        Close=>{
            if self.finder.direct || self.finder.context.take().is_none(){self.dismiss_find();return Task::none()}
            self.finder.at=0;
        }
        Clear=>{self.finder.recent.clear();self.refresh_hits()}
        Query(q)=>{self.finder.direct=false;self.finder.query=q;self.finder.context=None;self.refresh_hits()}
        PickPage(i)=>{if i<self.finder.hits.len(){self.finder.at=i}}
        Step(delta)=>{
            let n=self.finder.context.as_ref().map_or(self.finder.hits.len(),|k|self.commands(k).len());
            if n>0 {self.finder.at=(self.finder.at as i32+delta).rem_euclid(n as i32) as usize}
        }
        Menu=>{
            if let Some(h)=self.finder.hits.get(self.finder.at){
                if self.finder.context.is_none() && !self.commands(&h.key).is_empty(){self.finder.context=Some(h.key.clone());self.finder.at=0}
            }
        }
        Activate=>return self.find_action(if self.finder.context.is_some(){Run(self.finder.at)}else{Pick(self.finder.at)}),
        Pick(_) | Run(_) | Report(..)=>{
            let (k,setting,index)=match a{
                Report(companion, id) => (Key(if companion { 15 } else { 8 }, id, companion), None, 0),
                Pick(i)=>{let Some(h)=self.finder.hits.get(i)else{return Task::none()};(h.key.clone(),h.setting,0)}
                Run(i)=>{let Some(k)=self.finder.context.clone()else{return Task::none()};(k,None,i)}
                _=>unreachable!()
            };
            if (self.page==18 && self.adventures.draft.is_some()) || (self.page==5 && self.form.is_some()) || (self.page==6 && matches!(self.companions.screen,companions::Screen::Identity|companions::Screen::Build)) ||
                (self.page==k.0 && (self.prefs.is_some()||self.tasks.draft.is_some()||self.player.page==player::Page::Editor||self.achievements.editing()||self.crafting.editing()||self.economy.form.is_some()||self.journal.editing())){
                self.finder.hint="Finish or cancel the current edit first. Press Escape to go back.".into();
                return focus()
            }
            if self.editor.as_ref().is_some_and(|e|!e.search_ready() || (e.focused() && k.0!=12)){
                self.finder.hint="Close the Notes dialog or exit Focus before changing sections.".into();return focus()
            }
            if !k.1.is_empty() && k.resolve(self).is_none(){self.finder.context=None;self.refresh_hits();return focus()}
            if self.page==12 && k.0==12 && !self.save_notes(){
                self.finder.hint="The current note could not be saved. Return to Notes and try again.".into();
                return focus()
            }
            self.dismiss_find();
            let nav=if self.page!=k.0 || k.1.is_empty(){self.update(Msg::Page(k.0))}else{Task::none()};
            if self.page!=k.0 {return nav}
            if let Some(g)=setting{
                self.finder.group=Some(g);
                if g<4{return Task::batch([nav,self.update(Msg::Pref(appearance::Action::Edit))])}
            }
            if let Some((_,action))=self.commands(&k).into_iter().nth(index){
                if k.0==12 && self.editor.is_none(){return nav}
                return Task::batch([nav,self.update(action)])
            }
            return nav
        }
        _=>return Task::none(),
    }
    focus()
 }
 pub(super) fn find_view(&self)->El<'_>{
    let f=&self.finder;
    let mut body=column![
        row![heading(if f.scope{"Search settings"}else{"Search workspace"}),horizontal_space(),crate::keys::button(bt("Back   Esc")).on_press(Msg::Find(Action::Close))].spacing(10),
        text_input("Type to search…",&f.query).id(text_input::Id::new("workspace-find")).on_input(|q|Msg::Find(Action::Query(q))).on_submit(Msg::Find(Action::Activate)).padding(12),
        txt("Up / Down to select    ·    Enter to open    ·    Shift+F10 for record actions"),
        txt("F6 opens navigation. Use Tab to move between controls and arrows to adjust choices.").size(crate::typography::px(14))
    ].spacing(10);
    if !f.hint.is_empty(){body=body.push(txt(&f.hint).style(appearance::paint(GOLD)))}
    if let Some(k)=&f.context{
        if let Some((_,v))=k.resolve(self){body=body.push(txt(describe(v).0))}
        for (i,(name,_)) in self.commands(k).iter().enumerate(){
            let b=crate::keys::button(bt(*name)).on_press(Msg::Find(Action::Run(i))).width(Fill);
            body=body.push(if i==f.at{b}else{b.style(button::secondary)});
        }
    }else{
        if f.query.is_empty() && !f.scope && f.hits.first().is_some_and(|h|!h.key.1.is_empty()){
            body=body.push(row![txt("Recent this session"),horizontal_space(),crate::keys::button(bt("Clear recent")).on_press(Msg::Find(Action::Clear))]);
        }
        if f.hits.is_empty(){body=body.push(txt("No matches. Try a shorter search."))}
        let start=f.at/PAGE*PAGE;
        let mut last=None;
        for (i,h) in f.hits.iter().enumerate().skip(start).take(PAGE){
            let p=h.key.0;
            if last!=Some(p){body=body.push(label(PAGES[p].0));last=Some(p)}
            let name=format!("{}{}{}",if i==f.at{"›  "}else{""},h.title,if self.section_hidden(p){"   (hidden from navigation)"}else{""});
            let b=crate::keys::button(bt(name)).on_press(Msg::Find(Action::Pick(i))).width(Fill).padding(9);
            let b=if i==f.at{b}else{b.style(button::secondary)};
            body=body.push(if h.key.1.is_empty(){El::from(b)}else{iced::widget::mouse_area(b).on_right_press(Msg::Find(Action::Context(p,h.key.1.clone(),h.key.2))).into()});
        }
        if f.hits.len()>PAGE{
            body=body.push(row![
                crate::keys::button(bt("Previous")).on_press_maybe((start>0).then_some(Msg::Find(Action::PickPage(start.saturating_sub(PAGE))))),
                txt(format!("{}–{} of {}",start+1,(start+PAGE).min(f.hits.len()),f.hits.len())),
                crate::keys::button(bt("Next")).on_press_maybe((start+PAGE<f.hits.len()).then_some(Msg::Find(Action::PickPage(start+PAGE))))
            ].spacing(12).align_y(Alignment::Center));
        }
    }
    scrollable(container(body.max_width(830)).center_x(Fill).padding(24)).height(Fill).into()
 }
}

pub(crate) fn shortcut(key:&str,m:iced::keyboard::Modifiers)->bool {
    m.control() && m.shift() && !m.alt() && !m.logo() && key.eq_ignore_ascii_case("f")
}
#[cfg(test)]
mod tests{
 use super::*;
 use iced::keyboard::Modifiers as M;
 use serde_json::json;
 #[test]
 fn specific_chord(){
    assert!(shortcut("F",M::CTRL|M::SHIFT));
    assert!(!shortcut("f",M::CTRL));
    assert!(!shortcut("k",M::CTRL));
    assert!(!shortcut("f",M::CTRL|M::SHIFT|M::ALT));
 }
 #[test]
 fn content_only(){
    assert!(matches_record(&json!({"nativeDoc":[["He",{}],["aler",{}]]}),"healer"));
    assert!(matches_record(&json!({"builds":[{"name":"Warden"}]}),"warden"));
    assert!(!matches_record(&json!({"photo":"secret","attachments":[{"bytes":"secret"}]}),"secret"));
 }
 #[test]
 fn history_and_hidden(){
    let mut app=App::default();
    app.setup=None;
    app.store.native=true;
    app.reference.data=json!({"settings":{"hiddenSections":["companions"]},"items":[],"companions":[{"id":"c","name":"Sharp"}]});
    app.track(&Msg::Companion(companions::Action::Open(0)));
    app.refresh_hits();
    assert_eq!(app.finder.recent.len(),1);
    app.finder.query="sharp".into();
    app.refresh_hits();
    assert_eq!(app.finder.hits.len(),1);
    app.reference.data["companions"]=json!([]);
    app.refresh_hits();
    assert!(app.finder.hits.is_empty() && app.finder.recent.is_empty());
 }
}

#[test]
fn settings_and_keyboard_navigation(){
    let mut app=App::default();
    app.setup=None;
    app.store.native=true;
    app.store.blocked=false;
    app.reference.data=crate::setup::fresh();
    let _=app.update(Msg::Find(Action::Settings));
    let _=app.update(Msg::Find(Action::Query("mute".into())));
    assert!(app.finder.open);
    assert_eq!(app.finder.hits.len(),1);
    assert_eq!(app.finder.hits[0].setting,Some(2));
    let _=app.update(Msg::Find(Action::Activate));
    assert_eq!(app.page,13);
    assert!(app.prefs.is_some());
    assert_eq!(app.finder.group,Some(2));
    let _=app.update(Msg::Pref(appearance::Action::Cancel));
    let _=app.update(Msg::Find(Action::Navigate));
    let _=app.update(Msg::Find(Action::Step(-1)));
    assert_eq!(app.finder.hits[app.finder.at].key.0,13);
    let _=app.update(Msg::ExitDecision(false));
    assert!(!app.finder.open);
}
#[test]
fn large_search_and_draft_protection(){
    use serde_json::json;
    let mut app=App::default();
    app.setup=None;
    app.store.native=true;
    app.page=2;
    let items:Vec<_>=(0..5000).map(|n|json!({"id":format!("d{n}"),"title":format!("Test entry {n}"),"type":"daily"})).collect();
    app.reference.data=json!({"items":items,"settings":{}});
    app.tasks.draft=Some(json!({"title":"Unsaved"}));
    let _=app.update(Msg::Find(Action::Open));
    let _=app.update(Msg::Find(Action::Query("test entry".into())));
    assert_eq!(app.finder.hits.len(),5000);
    let _=app.update(Msg::Find(Action::Step(-1)));
    assert_eq!(app.finder.at,4999);
    let _=app.update(Msg::Find(Action::Activate));
    assert!(app.finder.open);
    assert_eq!(app.tasks.draft.as_ref().unwrap()["title"],"Unsaved");
    let _=app.update(Msg::Find(Action::Query("nothing matches".into())));
    assert!(app.finder.hits.is_empty());
    let _=app.update(Msg::Find(Action::Activate));
    assert!(app.finder.open);
}
