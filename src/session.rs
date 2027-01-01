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
    pub fn recorded(seconds:u64)->Self{
        Self{elapsed:Duration::from_secs(seconds),stopped:true,..Default::default()}
    }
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
    pub photo:String,pub party:[String;4],pub opening:Option<[i64;2]>,pub result:Option<[i64;2]>,
    pub checkpoint:Option<u64>,pub elapsed:u64,pub timer_stopped:bool,
    pub notes:String, pub selected:usize, pub seconds:u64, pub finished:String,
}
impl Activity {
    // Tasks and achievements retain their IDs through title edits. Companion
    // dailies share a roster key, so their titles still distinguish activities.
    fn same_source(&self,kind:&str,key:&str,title:&str)->bool {
        self.kind==kind && self.key==key &&
            ((!key.is_empty() && kind!="Companion daily") || self.title==title)
    }
}
impl Plan {
    fn template(&self)->Self {
        let mut copy=self.clone();
        copy.notes.clear();copy.party=Default::default();copy.result=None;copy.opening=None;copy.elapsed=0;copy.timer_stopped=false;copy.checkpoint=None; copy.seconds=0; copy.selected=0; copy.finished.clear();
        for a in &mut copy.steps {a.done=false;a.skipped=false;a.report.clear();a.recorded=None;}
        copy
    }
    // The row being edited and the activity being played are independent.
    fn reorder(&mut self,from:usize,to:usize){
        let step=self.steps.remove(from);
        self.steps.insert(to,step);
        let current=self.selected;
        self.selected=if current==from {to}
            else if from<current && current<=to {current-1}
            else if to<=current && current<from {current+1}
            else {current};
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
        ("Companion testing day",[
            ("World boss baseline","Companion test","Choose one boss and record the companion’s time, lowest health and any help you give."),
            ("Repeat the same boss","Companion test","Keep the build and your assistance the same to check consistency."),
            ("Test against a group","Companion test","Watch positioning and target choice when several enemies attack."),
            ("Compare the reports","Custom","Compare the two boss runs separately from the group fight."),
            ("Record one build change","Custom","Note which skill or gear piece to try next time."),
        ]),
        ("Daily routine",[
            ("Crafting writs","Custom","Pick up today’s writs and turn in the finished items."),
            ("Random dungeon","Custom","Queue for the daily reward on your chosen character."),
            ("Undaunted pledges","Custom","Check today’s pledges and turn in any you finish."),
            ("Companion dailies","Custom","Complete the dailies you picked for your companion."),
            ("Check research","Custom","Start another trait if a research slot is free."),
        ]),
        ("Relaxed exploration",[
            ("Choose a starting point","Custom","Travel to a wayshrine in a zone you feel like exploring."),
            ("Follow a side quest","Custom","Pick up a story nearby and follow it at your own pace."),
            ("Discover a landmark","Custom","Visit an undiscovered location along the way."),
            ("Explore a delve","Custom","Look for the local story and skyshard."),
            ("Mark a place to return to","Custom","Save a favorite spot in your session notes."),
        ]),
        ("Gold farming",[
            ("Choose a farming route","Custom","Pick a resource or item to gather and note your starting location."),
            ("Gather materials","Custom","Run the route and note how many items you collected."),
            ("Sell or list items","Custom","Record direct sales and listing fees in Economy."),
            ("Collect trader proceeds","Custom","Record gold when it arrives. Leave unsold listings out of income."),
            ("Review net profit","Custom","Compare income and expenses for the session, excluding bank transfers."),
        ]),
    ].into_iter().map(|(name,steps)|Plan{
        name:name.into(), steps:steps.into_iter().map(|(title,kind,instructions)|Activity{
            title:title.into(),kind:kind.into(),instructions:instructions.into(),..Default::default()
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
    pub instructions:std::cell::OnceCell<iced::widget::text_editor::Content>,
    pub notes:std::cell::OnceCell<iced::widget::text_editor::Content>,
    pub replacing:Option<usize>,pub expanded:Option<usize>,pub custom_zone:Option<bool>,
    pub plan_expanded:bool,pub focus:bool,pub picking:bool,pub group:String,pub chosen:Vec<(String,String,String)>,
    pub filters:[String;6],pub dragging:Option<usize>,pub over:Option<usize>,pub cache:crate::scenery::Cache,
    pub deleting: Option<(usize,Value)>,
    pub open:bool, pub draft:Option<Plan>, pub recap:Option<usize>,
    pub clock:Clock, pub fight:Option<Clock>, pub reset_pending:bool, pub query:String, pub confirm:bool, pub editing_template:Option<usize>,
}
#[derive(Debug,Clone)]
pub enum Action {
    InstructionEdit(usize,iced::widget::text_editor::Action),NoteEdit(iced::widget::text_editor::Action),Expand(usize),CustomZone(bool),ShowPlan(bool),Focus,ReplaceSource(usize),Picker(bool),Group(String),Mark((String,String,String),bool),Insert,
    Filter(usize,String),Clear,HistoryFor(String,usize),Carry(usize),Photo(bool),Recover(bool),
    Drag(usize),Hover(usize),DropStep(bool),
    AskDelete(usize), KeepSession, DeleteSession,
    Open(bool), Edit, Cancel, New(usize), Template(usize), Duplicate(usize), Save(bool),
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
        "Achievement"=>{
            let (i,t)=crate::companions::rows(&app.reference.data,"achievements").iter().enumerate().find(|(_,t)|t["id"]==a.key)?;
            Some((crate::achievements::done(t),Msg::Achievement(crate::achievements::Action::Complete(i))))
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
    if p.checkpoint.is_none() && app.play.fight.is_none()
        && p.steps.get(p.selected).is_none_or(|a|a.done || a.skipped){
        p.advance();
    }
}
pub fn party(d:&Value,p:&Plan)->[String;4]{
    let find=|rows:&[Value],id:&str|rows.iter().find(|c|!id.is_empty() && c["id"]==id).map(|c|journal::val(&c["name"])).unwrap_or_default();
    let c=journal::arr(d,"companions").iter().find(|c|c["id"]==p.companion).unwrap_or(&Value::Null);
    let mut names=[find(journal::arr(d,"characters"),&p.character),journal::val(&c["name"]),find(journal::arr(c,"builds"),&p.build),find(journal::arr(d,"playerBuilds"),&p.player)];
    for (i,n) in names.iter_mut().enumerate(){if !p.party[i].is_empty(){*n=p.party[i].clone()}}
    names
}
fn ledger(d:&Value)->[i64;2]{
    let b=crate::economy::balances(d);
    [b.income as i64,b.expense as i64]
}
pub fn link(data:&mut Value,index:usize,report:&Value,comp:bool)->Result<()>{
    let mut book=read(data)?;
    let p=book.active.as_mut().ok_or("Session ended")?;
    let a=p.steps.get_mut(index).ok_or("Activity removed")?;
    if p.selected!=index || a.done || a.skipped || a.kind!=if comp {"Companion test"} else {"Player test"} || !a.report.is_empty(){
        return Err("Reopen the planned test.".into())
    }
    p.checkpoint=None;
    a.recorded=None;
    a.report=journal::val(&report["id"]);a.done=true;a.skipped=false;
    p.advance();
    data["playSessions"]=json!(book);
    Ok(())
}
impl App {
    pub fn checkpoint_session(&mut self){
        if !self.store.native || self.store.blocked || (self.play.fight.is_none() && !self.play.clock.running()){return}
        let mut d=self.reference.data.clone();
        let p=&mut d["playSessions"]["active"];
        if !p.is_object(){return}
        if let Some(c)=&self.play.fight{p["checkpoint"]=json!(c.seconds())}
        if self.play.clock.running(){p["elapsed"]=json!(self.play.clock.seconds())}
        if let Err(e)=self.store.write_workspace(&mut self.reference,d,false){self.store.notice=e}
    }
    pub fn session_update(&mut self,a:Action)->Task<Msg>{
        if let Action::HistoryFor(ref id,i)=a{
            if self.page!=6 || !self.store.native{return Task::none()}
            let Ok(book)=read(&self.reference.data) else{return Task::none()};
            if !book.history.get(i).is_some_and(|p|&p.companion==id){return Task::none()}
            let nav=self.navigate(Msg::Page(0));
            self.play.open=true; self.play.recap=Some(i);return nav
        }
        if !self.store.native || self.page!=0 {return Task::none()}
        self.store.notice.clear();
        self.session_action(a).unwrap_or_else(|e|{self.store.notice=e;Task::none()})
    }
    fn session_action(&mut self,a:Action)->Result<Task<Msg>>{
        use Action::*;
        let mut book=read(&self.reference.data)?;
        let top=||iced::widget::scrollable::snap_to(iced::widget::scrollable::Id::new("main"),iced::widget::scrollable::RelativeOffset::START);
        if let Some(p)=book.active.as_mut(){
            if self.play.fight.is_none() && p.checkpoint.is_some() && !matches!(a,Recover(_)|Open(_)|ShowPlan(_)|Focus|Recap(_)|Report(_)|NoteEdit(_)|Field("notes",_)){
                return Err("Review the interrupted timer before changing activities.".into())
            }
            if !self.play.clock.running(){p.seconds=p.seconds.saturating_add(p.elapsed);p.elapsed=0;}
        }
        // Resolve external checklist and counter changes exactly as the two views do.
        // Journal linking reads the saved index, so persist a changed selection
        // before handing off to the wizard.
        if matches!(a,Test|Encounter(_)|Edit|Picker(true)|Carry(_)){
            if let Some(p)=book.active.as_mut(){
                let selected=p.selected;
                refresh(self,p);
                if selected!=p.selected && matches!(a,Test){
                    self.save_book(book.clone())?;
                }
            }
        }
        let starting=book.active.is_none() && matches!(a,Save(false)) && self.play.editing_template.is_none();
        let st=&mut self.play;
        if matches!(a,Edit|New(_)|Template(_)|Duplicate(_)|Cancel|Open(_)|Carry(_)|Expand(_)|Add(..)|Remove(_)|Insert|Select(_)|Field("instructions",_)){
            st.instructions=Default::default();
        }
        if matches!(a,Edit|New(_)|Template(_)|Duplicate(_)|Cancel|Open(_)|Carry(_)){
            st.replacing=None;st.expanded=None;st.custom_zone=None;st.picking=false;st.chosen.clear();st.group.clear();st.query.clear();st.dragging=None;st.over=None;
        }
        if !matches!(a,DeleteSession) { st.deleting = None; }
        if st.fight.is_some() && !matches!(a,Focus|ShowPlan(_)|Test|Encounter(_)|Timing(_)|NoteEdit(_)|Field("notes",_)|Open(_)|Cancel){
            return Err("Stop the encounter timer before switching activities.".into());
        }
        if !matches!(a,Encounter(Control::Reset)) {st.reset_pending=false}
        match a.clone() {
            HistoryFor(..)=>return Ok(Task::none()),
            Focus=>{st.focus=!st.focus;return Ok(top())}
            Filter(i,v)=>{if let Some(f)=st.filters.get_mut(i){*f=v}return Ok(Task::none())}
            Clear=>{st.filters=Default::default();st.query.clear();return Ok(Task::none())}
            ReplaceSource(i)=>{
                let step=st.draft.as_ref().and_then(|p|p.steps.get(i)).ok_or("Choose an activity first.")?;
                if step.key.is_empty() || step.recorded.is_some() || !step.report.is_empty(){return Err("Choose a linked task.".into())}
                st.replacing=Some(i);st.picking=true;st.chosen.clear();st.query.clear();st.group.clear();
                return Ok(top())
            }
            Picker(open)=>{
                st.replacing=None;
                if open && st.draft.is_none(){st.draft=book.active.clone();st.editing_template=None}
                st.picking=open;st.chosen.clear();st.query.clear();st.group.clear();return Ok(top())
            }
            Group(v)=>{st.group=v;return Ok(Task::none())}
            Mark(item,on)=>{if st.replacing.is_some(){st.chosen.clear()}st.chosen.retain(|x|x!=&item);if on{st.chosen.push(item)}return Ok(Task::none())}
            Insert=>{
                let p=st.draft.as_mut().ok_or("Missing plan")?;
                if let Some(i)=st.replacing{
                    let (kind,title,key)=st.chosen.pop().ok_or("Select a replacement first.")?;
                    if p.steps.iter().enumerate().any(|(j,b)|j!=i && b.same_source(&kind,&key,&title)){
                        return Err("Already in this plan.".into())
                    }
                    let step=p.steps.get_mut(i).ok_or("Activity no longer available.")?;
                    let instructions=std::mem::take(&mut step.instructions);
                    *step=Activity{kind,title,key,instructions,..Default::default()};
                    st.expanded=Some(i);st.replacing=None;
                }else{
                    if st.chosen.is_empty(){return Err("Select at least one activity.".into())}
                    for (kind,title,key) in st.chosen.drain(..){
                        if key.is_empty() || !p.steps.iter().any(|b|b.same_source(&kind,&key,&title)){
                            p.steps.push(Activity{kind,title,key,..Default::default()})
                        }
                    }
                    st.expanded=None;
                }
                st.picking=false;st.query.clear();return Ok(top())
            }
            Drag(i)=>{st.dragging=Some(i);st.over=None;return Ok(Task::none())}
            Hover(i)=>{if st.dragging.is_some(){st.over=Some(i)}return Ok(Task::none())}
            DropStep(ok)=>{
                if let (Some(i),Some(j),Some(p))=(st.dragging.take(),st.over.take(),st.draft.as_mut()){
                    if ok && i<p.steps.len() && j<p.steps.len(){p.reorder(i,j);st.expanded=None}
                }
                return Ok(Task::none())
            }
            Photo(remove)=>{
                let p=st.draft.as_mut().ok_or("Missing plan")?;
                if remove {p.photo.clear()}
                else if let Some(path)=rfd::FileDialog::new().add_filter("Landscape",&["jpg","jpeg","png","webp"]).pick_file(){
                    p.photo=crate::companions::banner::import(&crate::data::bounded(&path,25<<20).map_err(|e|e.to_string())?)?;
                }
                return Ok(Task::none())
            }
            Carry(i)=>{
                let mut p=book.history.get(i).ok_or("Missing recap")?.clone();
                p.steps.retain(|a|!a.done && a.report.is_empty());
                if p.steps.is_empty(){return Err("No unfinished activities.".into())}
                if let Some(active)=&book.active{
                    let mut base=active.clone();
                    for a in p.template().steps{
                        if !base.steps.iter().any(|b|b.same_source(&a.kind,&a.key,&a.title)){base.steps.push(a)}
                    }
                    st.draft=Some(base)
                }else{st.draft=Some(p.template())}
                st.editing_template=None;st.recap=None;return Ok(top())
            }
            Recover(keep)=>{
                let p=book.active.as_mut().ok_or("No active plan")?;
                if let Some(seconds)=p.checkpoint.take(){
                    if keep{p.steps.get_mut(p.selected).ok_or("Missing test")?.recorded=Some(seconds)}
                }
            }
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
                crate::adventures::detach(&mut data,&saved);
                crate::recovery::keep(&mut data,"history",i,saved)?;
                self.store.commit(&mut self.reference,data)?;
                st.recap = None;
                self.store.notice = crate::recovery::HELP.into();
                return Ok(top());
            }
            Open(on)=>{st.focus=false;st.query.clear();st.open=on;st.recap=None;st.confirm=false;return Ok(top())}
            Recap(i)=>{st.recap=Some(i);return Ok(top())}
            Cancel=>{st.draft=None;st.expanded=None;st.editing_template=None;st.confirm=false;return Ok(top())}
            Edit=>{st.draft=book.active.clone();st.editing_template=None;return Ok(top())}
            New(i)=>{
                let mut p=starters().into_iter().chain(book.templates.iter().cloned()).nth(i).unwrap_or_default().template();
                if i==1 {
                    for step in &mut p.steps {
                        if step.kind=="Custom" {
                            let mut matches=self.reference.rows("items").iter().filter(|t|t["type"]=="daily" && t["archived"]!=true && !journal::val(&t["id"]).is_empty() && journal::val(&t["title"]).eq_ignore_ascii_case(&step.title));
                            if let (Some(t),None)=(matches.next(),matches.next()){
                                step.kind="Task".into();step.key=journal::val(&t["id"]);
                            }
                        }
                    }
                }
                st.draft=Some(p);st.editing_template=None;st.query.clear();return Ok(top())
            }
            Duplicate(i)=>{
                let mut copy=book.templates.get(i).ok_or("Missing template")?.template();
                let base=format!("{} (copy)",copy.name);
                copy.name=base.clone();
                let mut n=2;
                while book.templates.iter().any(|t|t.name==copy.name){
                    copy.name=format!("{base} {n}");n+=1;
                }
                st.editing_template=Some(book.templates.len());
                st.draft=Some(copy);
                return Ok(top())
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
                    if i==book.templates.len(){book.templates.push(p.template())}
                    else{*book.templates.get_mut(i).ok_or("Template unavailable")?=p.template()}
                }else if template {book.templates.push(p.template())}
                else {
                    let mut saved=p.clone();
                    if starting {saved.opening=Some(ledger(&self.reference.data));saved.selected=0;
                        refresh(self,&mut saved);
                    }
                    if let Some(current)=&book.active{
                        saved.elapsed=current.elapsed;
                        saved.seconds=current.seconds;
                        refresh(self,&mut saved);
                    }
                    book.active=Some(saved)
                }
            }
            Field("search",x)=>{st.query=x;return Ok(Task::none())}
            InstructionEdit(i,edit)=>{
                if st.expanded!=Some(i){return Ok(Task::none())}
                if let Some(step)=st.draft.as_mut().and_then(|p|p.steps.get_mut(i)){
                    st.instructions.get_or_init(||iced::widget::text_editor::Content::with_text(&step.instructions));
                    if let Some(editor)=st.instructions.get_mut(){
                        editor.perform(edit);
                        step.instructions=editor.lines().map(|line|line.to_string()).collect::<Vec<_>>().join("\n");
                    }
                }
                return Ok(Task::none())
            }
            NoteEdit(edit)=>{
                let plan=book.active.as_mut().ok_or("No session")?;
                st.notes.get_or_init(||iced::widget::text_editor::Content::with_text(&plan.notes));
                if let Some(editor)=st.notes.get_mut(){
                    editor.perform(edit);
                    let value=editor.lines().map(|line|line.to_string()).collect::<Vec<_>>().join("\n");
                    if value==plan.notes{return Ok(Task::none())}
                    plan.notes=value;
                }
            }
            Field("notes",x)=>{st.notes=Default::default();book.active.as_mut().ok_or("No session")?.notes=x}
            CustomZone(on)=>{st.custom_zone=Some(on);return Ok(Task::none())}
            Expand(i)=>{
                if let Some(p)=st.draft.as_mut().filter(|p|i<p.steps.len()){
                    st.expanded=if st.expanded==Some(i){None}else{Some(i)};
                }
                return Ok(Task::none())
            }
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
                        _=>if let Some(step)=p.steps.get_mut(st.expanded.unwrap_or(p.selected)){
                            if k=="title"{step.title=x}else{step.instructions=x}
                        }
                    },
                    Add(kind,title,key)=>{
                        if !key.is_empty() && p.steps.iter().any(|a|a.same_source(&kind,&key,&title)){return Err("Already in this plan.".into())}
                        st.picking=false;st.expanded=Some(p.steps.len());p.steps.push(Activity{kind,title,key,..Default::default()});
                    }
                    Remove(i) if i<p.steps.len()=>{st.expanded=None;p.steps.remove(i);if i<p.selected{p.selected-=1}p.selected=p.selected.min(p.steps.len().saturating_sub(1))}
                    Move(i,j) if i<p.steps.len() && j<p.steps.len()=>{p.reorder(i,j);st.expanded=Some(j)}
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
                if step.done || step.skipped || !step.kind.ends_with(" test"){return Err("Select an open test.".into())}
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
                self.journal.timer=self.play.fight.clone().or_else(||step.recorded.map(Clock::recorded)).unwrap_or_default();
                self.journal.planned=Some(p.selected);
                return Ok(nav.chain(task))
            }
            Encounter(ctrl)=>{
                let p=book.active.as_mut().ok_or("No active session")?;
                let step=p.steps.get_mut(p.selected).ok_or("No current encounter")?;
                if !step.kind.ends_with(" test") || step.done || step.skipped {return Err("Select an open test.".into())}
                p.checkpoint=None;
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
                        let mut next=st.fight.clone().unwrap_or_default();
                        next.change(ctrl);
                        p.checkpoint=Some(next.seconds());
                        self.save_book(book)?;
                        self.play.fight=Some(next);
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
                p.timer_stopped=matches!(ctrl,Control::Stop);
                let mut next=st.clock.clone();
                next.change(ctrl);
                if !next.running(){p.elapsed=0;p.seconds=p.seconds.saturating_add(next.seconds());next=Clock::default()}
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
                p.seconds=p.seconds.saturating_add(st.clock.seconds());p.elapsed=0;
                p.finished=chrono::Utc::now().to_rfc3339();
                p.party=party(&self.reference.data,&p);
                if let Some(before)=p.opening{let now=ledger(&self.reference.data);p.result=Some([now[0]-before[0],now[1]-before[1]])}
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
                if matches!(a,Skip){
                    if step.done || step.skipped{return Ok(Task::none())}
                    step.skipped=true
                }
                else if !step.report.is_empty(){return Err("This activity has a saved report.".into())}
                else if !step.key.is_empty(){
                    let (_,msg)=source(self,step).ok_or("Source missing or ambiguous. Relink in Edit plan.".to_owned())?;
                    let t=self.update(msg);
                    if source(self,step).is_none_or(|(done,_)|done==step.done){return Ok(t)}
                    book=read(&self.reference.data)?;
                    let active=book.active.as_mut().ok_or("No session")?;
                    active.selected=selected; refresh(self,active);
                    self.save_book(book)?;
                    return Ok(t)
                }else{step.done=!step.done;step.skipped=false}
                if step.done || step.skipped {p.advance()}
            }
        }
        self.save_book(book)?;
        use crate::sounds::{notify,Cue};
        if starting || matches!(a,Finish){
            self.play.notes=Default::default();
            self.play.plan_expanded=false;
        }
        if starting{notify(&self.reference.data,Cue::Step)}
        if matches!(a,Finish){notify(&self.reference.data,Cue::Goal);self.play.focus=false;}
        if let Complete(i)=a{
            let done=self.reference.data["playSessions"]["active"]["steps"][i]["done"]==true;
            notify(&self.reference.data,if done{Cue::Task}else{Cue::Undo});
        }
        let st=&mut self.play;
        if matches!(a,Finish){st.plan_expanded=false;st.clock=Clock::default();st.recap=Some(0);st.confirm=false;return Ok(top())}
        if let Save(copy)=a {
            if !copy || st.editing_template.is_some(){st.query.clear();st.draft=None;st.editing_template=None}
            else {self.store.notice="Template saved.".into()}
            return Ok(top())
        }
        Ok(Task::none())
    }
    pub(crate) fn save_book(&mut self,book:Book)->Result<()>{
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
