//! Session data travels with the workspace. Live clocks use monotonic time only.
use crate::{App,Msg,journal,routines,tasks,store::Result};
use iced::Task;
use serde::{Serialize,Deserialize};
use serde_json::{Value,json};
use std::time::{Instant,Duration};

#[derive(Debug,Clone,Copy)]
pub enum Control { Start, Pause, Stop, Reset, Use, Keep }

#[derive(Default,Clone)]
pub struct Clock {
    start:Option<Instant>,
    elapsed:Duration,
    pub stopped:bool,
}
impl Clock {
    pub fn paused(&self)->bool { !self.running() && !self.stopped && !self.elapsed.is_zero() }
    pub fn running(&self)->bool { self.start.is_some() }
    pub fn seconds(&self)->u64 {
        (self.elapsed + self.start.map(|t|t.elapsed()).unwrap_or_default()).as_secs()
    }
    pub fn change(&mut self,c:Control) {
        match c {
            Control::Start if !self.running() && !self.stopped=> self.start=Some(Instant::now()),
            Control::Pause | Control::Stop=>{
                if let Some(t)=self.start.take(){self.elapsed+=t.elapsed()}
                if matches!(c,Control::Stop){self.stopped=true}
            }
            Control::Reset=>*self=Self::default(),
            _=>{}
        }
    }
}
pub fn time(s:u64)->String {
    if s>=3600 {format!("{}:{:02}:{:02}",s/3600,s/60%60,s%60)}
    else {format!("{}:{:02}",s/60,s%60)}
}

#[derive(Default,Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Activity {
    pub title:String, pub kind:String, pub key:String, pub instructions:String,
    pub done:bool, pub skipped:bool, pub report:String, pub recorded:Option<u64>,
}
#[derive(Default,Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Plan {
    pub name:String, pub character:String, pub companion:String, pub build:String,
    pub player:String, pub zone:String, pub steps:Vec<Activity>,
    pub notes:String, pub selected:usize, pub seconds:u64, pub finished:String,
}
impl Plan {
    fn template(&self)->Self {
        let mut copy=self.clone();
        copy.notes.clear(); copy.seconds=0; copy.selected=0; copy.finished.clear();
        for a in &mut copy.steps {a.done=false;a.skipped=false;a.report.clear();a.recorded=None;}
        copy
    }
    pub fn advance(&mut self) {
        let n=self.steps.len();
        if n==0 {self.selected=0;return}
        self.selected=self.selected.min(n-1);
        for offset in 1..=n {
            let i=(self.selected+offset)%n;
            if !self.steps[i].done && !self.steps[i].skipped {self.selected=i;break}
        }
    }
}
pub fn starters()->Vec<Plan>{
    [
        ("Companion testing day",vec!["Solo world boss","Group encounter","Dungeon","Review results","Update build notes"]),
        ("Daily routine",vec!["Crafting writs","Random dungeon","Undaunted pledges","Companion dailies","Check research","Reconcile gold"]),
        ("Relaxed exploration",vec!["Explore a zone","Complete a delve","Discover a wayshrine","Collect skyshards","Side quest"]),
        ("Gold farming",vec!["Record starting gold","Farming route","Sell materials","Collect trader proceeds","Reconcile balances"]),
    ].into_iter().enumerate().map(|(n,(name,steps))|Plan{
        name:name.into(), steps:steps.into_iter().enumerate().map(|(i,title)|Activity{
            title:title.into(),kind:if n==0 && i<3 {"Companion test"} else {"Custom"}.into(),..Default::default()
        }).collect(),..Default::default()
    }).collect()
}
#[derive(Default,Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Book {pub active:Option<Plan>, pub templates:Vec<Plan>, pub history:Vec<Plan>}
pub fn read(data:&Value)->Result<Book>{
    match data.get("playSessions"){
        None=>Ok(Book::default()),
        Some(v)=>serde_json::from_value(v.clone()).map_err(|_|"Could not read saved sessions. No changes made.".into())
    }
}
#[derive(Default)]
pub struct State {
    pub plan_expanded:bool,
    pub deleting: Option<(usize,Value)>,
    pub open:bool, pub draft:Option<Plan>, pub recap:Option<usize>,
    pub clock:Clock, pub fight:Option<Clock>, pub reset_pending:bool, pub query:String, pub confirm:bool, pub editing_template:Option<usize>,
}
#[derive(Debug,Clone)]
pub enum Action {
    ShowPlan(bool),
    AskDelete(usize), KeepSession, DeleteSession,
    Open(bool), Edit, Cancel, New(usize), Template(usize), Save(bool),
    Field(&'static str,String), Select(usize), Add(String,String,String), Move(usize,usize),
    Remove(usize), Complete(usize), Skip, Test, Report(usize), Timing(Control), Encounter(Control), Finish, Recap(usize),
}
pub fn source(app:&App,a:&Activity)->Option<(bool,Msg)>{
    match a.kind.as_str(){
        "Checklist"=>{
            let mut matches=app.planner.tasks.iter().enumerate().filter(|(_,t)|t.title==a.key);
            let (i,t)=matches.next()?;
            matches.next().is_none().then_some((t.done,Msg::Check(i,!t.done)))
        }
        "Companion daily"=>{
            let i=a.key.parse::<usize>().ok()?;
            let board=routines::board(&app.reference.data).ok()?;
            let mut matches=board.get(i)?.activities.iter().enumerate().filter(|(_,t)|t.title==a.title);
            let (j,t)=matches.next()?;
            matches.next().is_none().then_some((t.done,Msg::Routine(routines::Action::Edit(i,routines::Edit::Done(j,!t.done)))))
        }
        "Task"=>{
            let t=app.reference.rows("items").iter().find(|t|t["id"]==a.key)?;
            Some((tasks::completed(&app.reference.data,t),Msg::Tracker(tasks::Action::Done(a.key.clone()))))
        }
        _=>None
    }
}
pub fn refresh(app:&App,p:&mut Plan){
    for a in &mut p.steps {
        if let Some((done,_))=source(app,a){a.done=done;if done {a.skipped=false}}
    }
}
pub fn link(data:&mut Value,index:usize,report:&Value,comp:bool)->Result<()>{
    let mut book=read(data)?;
    let p=book.active.as_mut().ok_or("Session ended")?;
    let a=p.steps.get_mut(index).ok_or("Activity removed")?;
    if a.kind!=if comp {"Companion test"} else {"Player test"} || !a.report.is_empty(){
        return Err("Reopen the planned test.".into())
    }
    a.recorded=None;
    a.report=journal::val(&report["id"]);a.done=true;a.skipped=false;
    p.advance();
    data["playSessions"]=json!(book);
    Ok(())
}
impl App {
    pub fn session_update(&mut self,a:Action)->Task<Msg>{
        if !self.store.native || self.page!=0 {return Task::none()}
        self.store.notice.clear();
        self.session_action(a).unwrap_or_else(|e|{self.store.notice=e;Task::none()})
    }
    fn session_action(&mut self,a:Action)->Result<Task<Msg>>{
        use Action::*;
        let mut book=read(&self.reference.data)?;
        let top=||iced::widget::scrollable::snap_to(iced::widget::scrollable::Id::new("main"),iced::widget::scrollable::RelativeOffset::START);
        let st=&mut self.play;
        if !matches!(a,DeleteSession) { st.deleting = None; }
        if st.fight.is_some() && !matches!(a,ShowPlan(_)|Encounter(_)|Timing(_)|Field("notes",_)|Open(_)|Cancel){
            return Err("Stop the encounter timer before switching activities.".into());
        }
        if !matches!(a,Encounter(Control::Reset)) {st.reset_pending=false}
        match a.clone() {
            ShowPlan(expanded)=>{
                st.plan_expanded=expanded;
                return Ok(Task::none());
            }
            AskDelete(i) => {
                if !st.open || st.draft.is_some() || st.recap.is_some_and(|n| n != i) {
                    return Err("Open session history first.".into());
                }
                let saved = journal::arr(&self.reference.data["playSessions"],"history")
                    .get(i).ok_or("Session unavailable.")?;
                st.confirm = false;
                st.deleting = Some((i,saved.clone()));
                return Ok(top());
            }
            KeepSession => return Ok(top()),
            DeleteSession => {
                let (i,saved) = st.deleting.take().ok_or("Select a session to delete first.")?;
                let mut data = self.reference.data.clone();
                let history = data.pointer_mut("/playSessions/history")
                    .and_then(Value::as_array_mut).ok_or("History unavailable.")?;
                if !st.open || history.get(i) != Some(&saved) {
                    return Err("Session history changed. Select the session again.".into());
                }
                history.remove(i);
                self.store.commit(&mut self.reference,data)?;
                st.recap = None;
                self.store.notice = "Session deleted. Journal reports kept.".into();
                return Ok(top());
            }
            Open(on)=>{st.query.clear();st.open=on;st.recap=None;st.confirm=false;return Ok(top())}
            Recap(i)=>{st.recap=Some(i);return Ok(top())}
            Cancel=>{st.draft=None;st.editing_template=None;st.confirm=false;return Ok(top())}
            Edit=>{st.draft=book.active.clone();st.editing_template=None;return Ok(top())}
            New(i)=>{
                let mut p=starters().into_iter().chain(book.templates.iter().cloned()).nth(i).unwrap_or_default().template();
                if i<4 {
                    for step in &mut p.steps {
                        if step.kind=="Custom" {
                            if let Some(t)=self.reference.rows("items").iter().find(|t|t["type"]=="daily" && journal::val(&t["title"]).eq_ignore_ascii_case(&step.title)){
                                step.kind="Task".into();step.key=journal::val(&t["id"]);
                            }
                        }
                    }
                }
                st.draft=Some(p);st.editing_template=None;st.query.clear();return Ok(top())
            }
            Template(i)=>{st.draft=book.templates.get(i).cloned();st.editing_template=Some(i);return Ok(top())}
            Save(template)=>{
                let p=st.draft.as_ref().ok_or("Missing draft")?;
                if p.name.trim().is_empty() || p.steps.is_empty() || p.steps.iter().any(|a|a.title.trim().is_empty()){
                    return Err("Name the plan and each activity before saving.".into())
                }
                if let Some(old)=&book.active {
                    let changed=old.character!=p.character || old.companion!=p.companion || old.build!=p.build || old.player!=p.player;
                    if old.steps.iter().filter(|a|a.recorded.is_some()).any(|a|changed || !p.steps.iter().any(|b|b.recorded==a.recorded && b.kind==a.kind && b.title==a.title)){
                        return Err("Save the timed encounter or reset its time before changing the test or build.".into())
                    }
                }
                if let Some(i)=st.editing_template {
                    *book.templates.get_mut(i).ok_or("Template unavailable")?=p.template()
                }else if template {book.templates.push(p.template())}
                else {book.active=Some(p.clone())}
            }
            Field("search",x)=>{st.query=x;return Ok(Task::none())}
            Field("notes",x)=>book.active.as_mut().ok_or("No session")?.notes=x,
            Select(i) if st.draft.is_none()=>{let p=book.active.as_mut().ok_or("No session")?;
                if i<p.steps.len(){p.selected=i;p.steps[i].skipped=false}}
            Field(..)|Add(..)|Remove(_)|Move(..)|Select(_)=>{
                let p=st.draft.as_mut().ok_or("Edit a plan first")?;
                match a {
                    Field(k,x)=>match k {
                        "name"=>p.name=x,"zone"=>p.zone=x,
                        "character"=>{p.character=x;p.player.clear()},
                        "companion"=>{p.companion=x;p.build.clear()},
                        "build"=>p.build=x,"player"=>p.player=x,
                        _=>if let Some(step)=p.steps.get_mut(p.selected){
                            if k=="title"{step.title=x}else{step.instructions=x}
                        }
                    },
                    Add(kind,title,key)=>{
                        if !key.is_empty() && p.steps.iter().any(|a|a.kind==kind && a.key==key && a.title==title){return Err("Already in this plan.".into())}
                        p.selected=p.steps.len();p.steps.push(Activity{kind,title,key,..Default::default()});
                    }
                    Remove(i) if i<p.steps.len()=>{p.steps.remove(i);p.selected=i.min(p.steps.len().saturating_sub(1))}
                    Move(i,j) if i<p.steps.len() && j<p.steps.len()=>{p.steps.swap(i,j);p.selected=j}
                    Select(i) if i<p.steps.len()=>p.selected=i,
                    _=>{}
                }
                return Ok(Task::none())
            }
            Report(i)=>{
                let step=st.recap.and_then(|n|book.history.get(n)).or(book.active.as_ref())
                    .and_then(|p|p.steps.get(i)).ok_or("Missing activity")?;
                return Ok(self.update(Msg::Find(crate::ui::find::Action::Report(step.kind=="Companion test",step.report.clone()))))
            }
            Test=>{
                let p=book.active.as_ref().ok_or("No session")?;
                let step=p.steps.get(p.selected).ok_or("Select an encounter")?;
                let comp=step.kind=="Companion test";
                let page=if comp {15}else{8};
                if self.section_hidden(page){return Err("Enable this journal in Settings first.".into())}
                if comp && !self.reference.rows("companions").iter().any(|c|c["id"]==p.companion){
                    return Err("Choose a companion in Edit plan first.".into())
                }
                let nav=self.navigate(Msg::Page(page));
                let task=self.journal_update(journal::Action::New(comp));
                for (key,id) in [("companionId",&p.companion),("buildId",&p.build),("playerBuildId",&p.player),("target",&step.title)] {
                    if !id.is_empty() && (comp || !matches!(key,"companionId"|"buildId")){
                        let _=self.journal_update(journal::Action::Set("",key,id.clone()));
                    }
                }
                if let Some(seconds)=step.recorded {
                    let _=self.journal_update(journal::Action::Measure("damageDuration","s",time(seconds)));
                }
                self.journal.planned=Some(p.selected);
                return Ok(nav.chain(task))
            }
            Encounter(ctrl)=>{
                let p=book.active.as_mut().ok_or("No active session")?;
                let step=p.steps.get_mut(p.selected).ok_or("No current encounter")?;
                if !step.kind.ends_with(" test") || step.done {return Err("Select an open test.".into())}
                match ctrl {
                    Control::Reset=>{
                        if !st.reset_pending {st.reset_pending=true;return Ok(Task::none())}
                        step.recorded=None;
                    }
                    Control::Stop=>{
                        let clock=st.fight.as_mut().ok_or("Start timing first.")?;
                        clock.change(Control::Stop);
                        step.recorded=Some(clock.seconds());
                    }
                    Control::Start|Control::Pause if step.recorded.is_none()=>{
                        st.fight.get_or_insert_with(Clock::default).change(ctrl);
                        return Ok(Task::none())
                    }
                    _=>return Ok(Task::none()),
                }
                self.save_book(book)?;
                self.play.fight=None;
                self.play.reset_pending=false;
                return Ok(Task::none())
            }
            Timing(ctrl)=>{
                let p=book.active.as_mut().ok_or("No session")?;
                let mut next=st.clock.clone();
                next.change(ctrl);
                if !next.running(){p.seconds+=next.seconds();next=Clock::default()}
                self.save_book(book)?;
                self.play.clock=next;
                return Ok(Task::none())
            },
            Finish if !st.confirm=>{st.confirm=true;return Ok(Task::none())}
            Finish=>{
                let mut p=book.active.take().ok_or("No session")?;
                if p.steps.iter().any(|step|step.recorded.is_some()){
                    return Err("Open the timed test and save its report, or reset the time first.".into())
                }
                p.seconds+=st.clock.seconds();
                p.finished=chrono::Utc::now().to_rfc3339();
                refresh(self,&mut p);
                book.history.insert(0,p);
            }
            Complete(_) | Skip=>{
                let p=book.active.as_mut().ok_or("No session")?;
                refresh(self,p);
                if let Complete(i)=a {p.selected=i}
                let selected=p.selected;
                let step=p.steps.get_mut(p.selected).ok_or("Select an activity")?;
                if step.recorded.is_some(){return Err("Save the report or reset its time first.".into())}
                if matches!(a,Skip){step.skipped=true}
                else if !step.key.is_empty(){
                    let (_,msg)=source(self,step).ok_or("Source missing or ambiguous. Relink in Edit plan.".to_owned())?;
                    let t=self.update(msg);
                    if !self.store.notice.is_empty(){return Ok(t)}
                    book=read(&self.reference.data)?;
                    let active=book.active.as_mut().ok_or("No session")?;
                    active.selected=selected; refresh(self,active);
                    if active.steps.get(active.selected).is_some_and(|s|s.done){active.advance()}
                    self.save_book(book)?;
                    return Ok(t)
                }else{step.done=!step.done;step.skipped=false}
                if step.done || step.skipped {p.advance()}
            }
        }
        self.save_book(book)?;
        let st=&mut self.play;
        if matches!(a,Finish){st.plan_expanded=false;st.clock=Clock::default();st.recap=Some(0);st.confirm=false;return Ok(top())}
        if let Save(copy)=a {
            if !copy || st.editing_template.is_some(){st.query.clear();st.draft=None;st.editing_template=None}
            else {self.store.notice="Template saved.".into()}
            return Ok(top())
        }
        Ok(Task::none())
    }
    fn save_book(&mut self,book:Book)->Result<()>{
        let mut data=self.reference.data.clone();
        data["playSessions"]=json!(book);
        self.store.commit(&mut self.reference,data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing_resumes_without_losing_elapsed_time(){
        let mut t=Clock{elapsed:Duration::from_secs(450),..Default::default()};
        t.change(Control::Start);
        t.change(Control::Pause);
        t.change(Control::Stop);
        assert_eq!(time(t.seconds()),"7:30");
        assert_eq!(time(3723),"1:02:03");
        t.change(Control::Reset);
        assert_eq!(t.seconds(),0);
    }
    #[test]
    fn fresh_template_and_report_link(){
        let mut p=starters().remove(0);
        p.notes="Private run".into();
        p.seconds=450;
        let mut data=json!({"playSessions":{"active":p}});
        link(&mut data,0,&json!({"id":"report"}),true).unwrap();
        let current=read(&data).unwrap().active.unwrap();
        assert_eq!(current.selected,1);
        assert!(current.steps[0].done);
        assert_eq!(current.steps[0].report,"report");
        let clean=current.template();
        assert!(clean.notes.is_empty() && clean.steps[0].report.is_empty());
        assert_eq!(clean.seconds,0);
        assert!(!clean.steps[0].done);
        assert!(link(&mut data,0,&json!({"id":"duplicate"}),true).is_err());
    }
}
