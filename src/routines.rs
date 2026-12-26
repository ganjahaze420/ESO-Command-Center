// Stable slots, independent of the user's roster order and custom display names.
use crate::{App,Msg,data::Step,store::Result};
use iced::Task;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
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
        return Ok(std::array::from_fn(|_|Card{expanded:false,notes:String::new(),
            activities:["Review gear and skills","Complete a delve","Test combat performance"].into_iter()
                .map(|name|Step{title:name.into(),done:false}).collect()}));
    }
    let b:Board=serde_json::from_value(v["companionDailies"].clone())
        .map_err(|_|"Cannot read companion routines. Original data preserved.")?;
    if b.iter().any(|c|c.activities.len()>100){return Err("Too many companion activities.".into());}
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
    pub open:bool,
    pub filter:usize,
    pub confirm:bool,
}
#[derive(Clone,Debug)]
pub enum Action {
    Show(bool), Filter(usize), Ask(bool), Reset, Profile(usize), Journal(String),
    Edit(usize,Edit),
}
#[derive(Clone,Debug)]
pub enum Edit {
    Expand, Notes(String), Add, All, Title(usize,String), Done(usize,bool),
    Delete(usize), Move(usize,usize),
}
fn change(v:&mut Value,i:usize,edit:Edit)->Result<()> {
    use Edit::*;
    let mut b=board(v)?;
    let c=b.get_mut(i).ok_or("Missing companion")?;
    let list=&mut c.activities;
    match edit{
        Expand=>c.expanded = !c.expanded,
        Notes(s)=>c.notes=s,
        Add if list.len()<100=>list.push(Step{title:"New activity".into(),done:false}),
        All=>for a in list {a.done=true},
        Title(j,s) if j<list.len()=>list[j].title=s,
        Done(j,d) if j<list.len()=>list[j].done=d,
        Delete(j) if j<list.len()=>{list.remove(j);}
        Move(j,k) if j<list.len() && k<list.len()=>list.swap(j,k),
        _=>return Err("Activity unavailable or 100 activity limit reached.".into()),
    }
    v["companionDailies"]=json!(b);
    Ok(())
}
impl App {
    pub fn routine_update(&mut self,a:Action)->Task<Msg>{
        use Action::*;
        if !self.store.native || self.store.blocked {return Task::none()}
        match a {
            Show(open)=>{
                if self.page!=2 {
                    let task=self.update(Msg::Page(2));
                    if self.page==2 {self.routines.open=open;}
                    return task;
                }
                self.routines.open=open;
                self.routines.confirm=false;
            }
            Filter(i)=>self.routines.filter=i,
            Ask(b)=>self.routines.confirm=b,
            Profile(i)=>{
                let nav=self.update(Msg::Page(6));
                if self.page==6{return nav.chain(self.companion_update(crate::companions::Action::Open(i)))}
                return nav;
            }
            Journal(id)=>{
                let nav=self.update(Msg::Page(8));
                if self.page==8 {
                    let new=self.journal_update(crate::journal::Action::New(true));
                    return nav.chain(new).chain(self.journal_update(crate::journal::Action::Set("","companionId",id)));
                }
                return nav;
            }
            _=>{
                self.monitor(false);
                let mut v=self.reference.data.clone();
                let result=match a{
                    Reset if self.routines.confirm=>{reset(&mut v); Ok(())}
                    Edit(i,e)=>change(&mut v,i,e),
                    _=>return Task::none(),
                };
                self.routines.confirm=false;
                if let Err(e)=result.and_then(|_|self.store.commit(&mut self.reference,v)){self.store.notice=e;}
            }
        }
        Task::none()
    }
}
#[test]
fn routine_round_trip_and_reset()->Result<()>{
    let mut v=json!({"items":[]});
    assert_eq!(totals(&board(&v)?),(0,0,24));
    change(&mut v,0,Edit::Expand)?;
    change(&mut v,0,Edit::Notes("Keep".into()))?;
    change(&mut v,0,Edit::Add)?;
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
    assert_eq!(b[0].activities[0].title,"New activity");
    for _ in 0..4 {change(&mut v,0,Edit::Delete(0))?;}
    assert!(!board(&v)?[0].complete());
    Ok(())
}
