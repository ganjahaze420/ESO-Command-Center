// Stable slots, independent of the user's roster order and custom display names.
use crate::{App,Msg,data::Step,store::Result};
use iced::Task;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
pub const IDEAS:[&str;8]=[
    "Mages Guild daily", "Fighters Guild daily", "Bolgrul’s Undaunted delve daily",
    "High Isle delve daily", "Ashlander hunt daily", "Daily enchanting writ",
    "Daily alchemy writ", "Tales of Tribute daily",
];
pub const ROSTER:[(&str,&str,&str);8]=[
    ("comp_bastian","Bastian Hallix","Dragonknight"),
    ("comp_mirri","Mirri Elendis","Nightblade"),
    ("comp_isobel","Isobel Veloise","Templar"),
    ("comp_ember","Ember","Sorcerer"),
    ("comp_sharp","Sharp-as-Night","Warden"),
    ("comp_azandar","Azandar al-Cybiades","Arcanist"),
    ("comp_tanlorin","Tanlorin","Dragonknight / Soul Magic"),
    ("comp_zerith","Zerith-var","Necromancer"),
];
#[derive(Serialize,Deserialize,Clone)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub expanded:bool,
    #[serde(default,skip_serializing_if="std::collections::BTreeSet::is_empty")]
    pub pins:std::collections::BTreeSet<usize>,
    pub notes:String,
    pub activities:Vec<Step>,
}
impl Card {
    pub fn progress(&self)->(usize,usize){
        (self.activities.iter().filter(|x|x.done).count(),self.activities.len())
    }
    pub fn complete(&self)->bool{
        let (n,total)=self.progress();
        total>0 && n==total
    }
}
pub type Board=[Card;8];
pub fn board(v:&Value)->Result<Board>{
    if v["companionDailies"].is_null(){
        return Ok(std::array::from_fn(|i|Card{pins:Default::default(),expanded:true,notes:String::new(),
            activities:["Review gear and skills",IDEAS[i],"Test combat performance"].into_iter()
                .map(|name|Step{title:name.into(),done:false}).collect()}));
    }
    let b:Board=serde_json::from_value(v["companionDailies"].clone())
        .map_err(|_|"Cannot read companion routines. Original data preserved.")?;
    if b.iter().any(|c|c.activities.len()>100){return Err("Too many companion activities.".into());}
    if b.iter().any(|c|c.pins.iter().any(|&j|j>=c.activities.len())) {return Err("Invalid companion pin.".into());}
    Ok(b)
}
pub fn totals(b:&Board)->(usize,usize,usize){
    b.iter().fold((0,0,0),|(done,n,total),c|{
        let (a,z)=c.progress();
        (done+usize::from(c.complete()),n+a,total+z)
    })
}
pub fn reset(v:&mut Value){
    if let Some(cards)=v.get_mut("companionDailies").and_then(Value::as_array_mut){
        for c in cards {
            if let Some(items)=c["activities"].as_array_mut(){
                for item in items.iter_mut().filter(|x|x.is_object()){ item["done"]=json!(false); }
            }
        }
    }
}
#[derive(Default)]
pub struct State {
    pub adding: Option<usize>,
    pub pending:[String;8],
    pub pin_new:[bool;8],
    pub add_error:[String;8],
    pub draft:Option<(usize,Card,Card)>,
    pub manage:bool,
    pub more:Option<usize>,
    pub note:Option<usize>,
    pub warning:String,
    pub confirm:bool,
}
#[derive(Clone,Debug)]
pub enum Action {
    ToggleEntry(usize), TypeDaily(usize,String), PinNew(usize,bool), AddDaily(usize),
    ExpandAll(bool), Begin(usize), Cancel, Save, Manage, More(usize), Note(usize),
    Include(usize,bool), Auto(bool), Unlock(usize,bool), Suggest(String),
    Show(bool), Filter(usize), Ask(bool), Reset, Profile(usize), Journal(String),
    Edit(usize,Edit),
}
#[derive(Clone,Debug)]
pub enum Edit {
    Expand, Notes(String), Add, All, Title(usize,String), Done(usize,bool),
    Pin(usize), Delete(usize), Move(usize,usize),
}
fn append_daily(v:&mut Value,i:usize,text:&str,pin:bool)->Result<()> {
    let mut cards=board(v)?;
    let card=cards.get_mut(i).ok_or("Choose a companion.")?;
    let title=text.trim();
    if title.is_empty(){return Err("Enter a daily activity first.".into())}
    if card.activities.iter().any(|a|a.title.trim().eq_ignore_ascii_case(title)){
        return Err("This activity is already on the list.".into())
    }
    if card.activities.len()>=100{return Err("This routine already has 100 activities.".into())}
    if pin {card.pins.insert(card.activities.len());}
    card.activities.push(Step{title:title.into(),done:false});
    card.expanded=true;
    v["companionDailies"]=json!(cards);
    if v["settings"]["routineFilter"]==2 {v["settings"]["routineFilter"]=json!(0);}
    Ok(())
}
fn change(v:&mut Value,i:usize,edit:Edit)->Result<()> {
    let mut b=board(v)?;
    let c=b.get_mut(i).ok_or("Missing companion")?;
    apply(c,edit)?;
    v["companionDailies"]=json!(b);
    Ok(())
}
fn apply(c:&mut Card,edit:Edit)->Result<()> {
    use Edit::*;
    let list=&mut c.activities;
    match edit{
        Expand=>c.expanded = !c.expanded,
        Notes(s)=>c.notes=s,
        Add if list.len()<100=>list.push(Step{title:"New activity".into(),done:false}),
        All=>for a in list {a.done=true},
        Title(j,s) if j<list.len()=>list[j].title=s,
        Done(j,d) if j<list.len()=>list[j].done=d,
        Pin(j) if j<list.len()=>{if !c.pins.remove(&j){c.pins.insert(j);}}
        Delete(j) if j<list.len()=>{
            list.remove(j);
            c.pins=c.pins.iter().copied().filter(|&p|p!=j).map(|p|if p>j{p-1}else{p}).collect();
        }
        Move(j,k) if j<list.len() && k<list.len()=>{
            list.swap(j,k);
            let a=c.pins.remove(&j);
            let b=c.pins.remove(&k);
            if a {c.pins.insert(k);}
            if b {c.pins.insert(j);}
        }
        _=>return Err("Activity unavailable or 100 activity limit reached.".into()),
    }
    Ok(())
}
pub fn included(v:&Value,i:usize)->bool {
    v["settings"]["routineHidden"][ROSTER[i].0]!=true
}
pub fn profile(v:&Value,i:usize)->Option<(usize,&Value)>{
    let (id,name,_)=ROSTER[i];
    let rows=crate::companions::rows(v,"companions");
    rows.iter().enumerate().find(|(_,p)|p["id"]==id)
        .or_else(||rows.iter().enumerate().find(|(_,p)|p["name"]==name))
}
pub fn unlocked(v:&Value,i:usize)->bool {
    v["settings"]["routineUnlocked"][ROSTER[i].0].as_bool().unwrap_or_else(||
        profile(v,i).is_some_and(|(_,p)|p["questProgress"]=="Completed" ||
            !crate::companions::val(p,"rapport").is_empty()))
}
fn toggle(slot:&mut Option<usize>,i:usize){
    *slot=if *slot==Some(i){None}else{Some(i)};
}
impl App {
    pub fn routine_update(&mut self,a:Action)->Task<Msg>{
        use Action::*;
        if !self.store.native || self.store.blocked {return Task::none()}
        if let Some((i,_,draft))=&mut self.routines.draft {
            let result:Result<()>=match &a {
                Edit(j,e) if j==i=>apply(draft,e.clone()),
                Suggest(title)=>if draft.activities.len()>=100{Err("100 activity limit reached.".into())}else{
                    draft.activities.push(Step{title:title.clone(),done:false}); Ok(())
                },
                Cancel=>{self.routines.draft=None;self.routines.warning.clear();return Task::none()}
                Save=>Ok(()),
                _=>return Task::none(),
            };
            self.routines.warning=result.err().unwrap_or_default();
            if !matches!(a,Save){return Task::none()}
        }
        match a {
            ToggleEntry(i) if i < 8 => toggle(&mut self.routines.adding, i),
            TypeDaily(i,s) if i<8=>{
                self.routines.pending[i]=s;
                self.routines.add_error[i].clear();
            }
            PinNew(i,on) if i<8=>self.routines.pin_new[i]=on,
            AddDaily(i) if i<8=>{
                self.monitor(false);
                let mut v=self.reference.data.clone();
                let result=append_daily(&mut v,i,&self.routines.pending[i],self.routines.pin_new[i])
                    .and_then(|_|self.store.commit(&mut self.reference,v));
                match result {
                    Err(e)=>self.routines.add_error[i]=e,
                    Ok(())=>{
                        self.routines.adding = None;
                        self.routines.pending[i].clear();
                        self.routines.pin_new[i]=false;
                        self.routines.add_error[i].clear();
                    }
                }
            }
            Begin(i)=>{
                if let Ok(b)=board(&self.reference.data) {
                    if let Some(c)=b.get(i) {
                        self.routines.draft=Some((i,c.clone(),c.clone()));
                        self.routines.more=None;
                        self.routines.warning.clear();
                        return iced::widget::scrollable::snap_to(iced::widget::scrollable::Id::new("main"),iced::widget::scrollable::RelativeOffset::START);
                    }
                }
            }
            More(i)=>toggle(&mut self.routines.more,i),
            Note(i)=>toggle(&mut self.routines.note,i),
            Manage=>self.routines.manage = !self.routines.manage,
            Show(open)=>return self.update(Msg::Page(if open {14}else{2})),
            Ask(b)=>self.routines.confirm=b,
            Profile(i)=>{
                let nav=self.update(Msg::Page(6));
                if self.page==6{return nav.chain(self.companion_update(crate::companions::Action::Open(i)))}
                return nav;
            }
            Journal(id)=>{
                let nav=self.update(Msg::Page(15));
                if self.page==15 {
                    let new=self.journal_update(crate::journal::Action::New(true));
                    return nav.chain(new).chain(self.journal_update(crate::journal::Action::Set("","companionId",id)));
                }
                return nav;
            }
            _=>{
                use crate::sounds::Cue;
                self.monitor(false);
                let mut v=self.reference.data.clone();
                let mut sound=None;
                let saving=matches!(a,Save);
                let result=(||->Result<()>{
                    match a{
                        Reset if self.routines.confirm=>reset(&mut v),
                        ExpandAll(open)=>{let mut b=board(&v)?;for (i,c) in b.iter_mut().enumerate(){if included(&v,i){c.expanded=open;}} v["companionDailies"]=json!(b);}
                        Filter(i) if i<5=>v["settings"]["routineFilter"]=json!(i),
                        Auto(on)=>v["settings"]["routineCollapse"]=json!(on),
                        Include(i,on)|Unlock(i,on) if i<8=>{
                            let (key,value)=if matches!(a,Include(..)){("routineHidden",!on)}else{("routineUnlocked",on)};
                            if !v["settings"][key].is_object(){v["settings"][key]=json!({});}
                            v["settings"][key][ROSTER[i].0]=json!(value);
                        }
                        Save=>{
                            let (i,original,draft)=self.routines.draft.as_ref().ok_or("No routine selected")?;
                            let mut cards=board(&v)?;
                            let current=&cards[*i];
                            if current.pins!=original.pins || current.notes!=original.notes || current.activities!=original.activities{
                                return Err("The daily reset or another change updated this routine. Cancel and reopen it before editing.".into())
                            }
                            if draft.activities.iter().any(|a|a.title.trim().is_empty()){
                                return Err("Name each activity or remove the blank row.".into())
                            }
                            cards[*i]=draft.clone();
                            cards[*i].expanded=true;
                            v["companionDailies"]=json!(cards);
                        }
                        Edit(i,e) if i<8=>{
                            let before=board(&v)?[i].progress().0;
                            change(&mut v,i,e)?;
                            let card=&board(&v)?[i];
                            let after=card.progress().0;
                            sound=if after<before{Some(Cue::Undo)}else if after==before{None}
                                else if card.complete(){Some(Cue::Task)}else{Some(Cue::Step)};
                            if sound==Some(Cue::Task) && v["settings"]["routineCollapse"]==true{
                                v["companionDailies"][i]["expanded"]=json!(false);
                            }
                        }
                        _=>return Ok(()),
                    }
                    self.store.commit(&mut self.reference,v)
                })();
                self.routines.confirm=false;
                match result{
                    Err(e) if saving=>self.routines.warning=e,
                    Err(e)=>self.store.notice=e,
                    Ok(())=>{
                        if saving {self.routines.draft=None;}
                        if let Some(cue)=sound {crate::sounds::notify(&self.reference.data,cue);}
                    }
                }
            }
        }
        Task::none()
    }
}
#[test]
fn quick_add_pins_only_the_new_activity()->Result<()> {
    let mut data=json!({"settings":{"routineFilter":2}});
    let original=board(&data)?[4].activities.clone();
    append_daily(&mut data,4,"  Hunt a world boss  ",true)?;
    let saved=data.clone();
    assert!(append_daily(&mut data,4,"hunt a world boss",false).is_err());
    assert!(append_daily(&mut data,4,"  ",false).is_err());
    assert_eq!(data,saved);
    assert_eq!(data["settings"]["routineFilter"],0);
    reset(&mut data);
    let b=board(&data)?;
    assert_eq!(&b[4].activities[..3],original.as_slice());
    assert!(b[4].pins.contains(&3));
    assert_eq!(b[4].activities[3].title,"Hunt a world boss");
    assert!(!b[4].activities[3].done);
    assert_eq!(b[0].activities.len(),3);
    Ok(())
}
#[test]
fn routine_round_trip_and_reset()->Result<()>{
    let mut v=json!({"items":[]});
    assert_eq!(totals(&board(&v)?),(0,0,24));
    change(&mut v,0,Edit::Notes("Keep".into()))?;
    change(&mut v,0,Edit::Add)?;
    change(&mut v,0,Edit::Pin(3))?;
    change(&mut v,0,Edit::Move(3,0))?;
    change(&mut v,0,Edit::All)?;
    change(&mut v,1,Edit::Done(0,true))?;
    let mut v:Value=serde_json::from_slice(&serde_json::to_vec(&v).unwrap()).unwrap();
    crate::cycles::reset(&mut v,"weekly");
    assert_eq!(totals(&board(&v)?),(1,5,25));
    crate::cycles::reset(&mut v,"daily");
    let b=board(&v)?;
    assert_eq!(totals(&b),(0,0,25));
    assert!(b[0].expanded);
    assert_eq!(b[0].notes,"Keep");
    assert!(b[0].pins.contains(&0));
    assert_eq!(b[0].activities[0].title,"New activity");
    for _ in 0..4 {change(&mut v,0,Edit::Delete(0))?;}
    assert!(!board(&v)?[0].complete());
    assert!(board(&v)?[0].pins.is_empty());
    Ok(())
}
