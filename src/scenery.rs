//! Local Dashboard artwork, per-scene placement and editing state.
use crate::{App,Msg,companions::{rows,val,banner},dashboard};
use iced::{Point,Task,widget::{image::Handle,scrollable}};
use serde_json::{Value,json};
use std::cell::RefCell;
use base64::{Engine,engine::general_purpose::STANDARD};
use image::DynamicImage;


#[derive(Clone,Default)]
pub struct Pictures {pub sharp:Option<Handle>,pub soft:Option<Handle>}
#[derive(Default)]
pub struct Cache(RefCell<Option<(String,Pictures)>>);
pub fn number(v:&Value,k:&str,default:u64,min:u64,max:u64)->u64{
    v[k].as_u64().unwrap_or(default).clamp(min,max)
}
pub fn person(d:&Value,selected:&str)->(String,String){
    let active=&d["playSessions"]["active"];
    let who=if selected.is_empty(){val(active,"character")}else{selected};
    let who=rows(d,"characters").iter().find(|c|c["id"]==who).map(|_|who).unwrap_or("");
    let companion=if active["character"]==who{val(active,"companion")}else{""};
    let companion=rows(d,"companions").iter().find(|c|c["id"]==companion).map(|_|companion).unwrap_or("");
    (who.to_owned(),companion.to_owned())
}
pub fn scope(who:&str,c:&str)->String{
    if who.is_empty(){"default".into()}else{json!([who,c]).to_string()}
}
pub fn current(d:&Value,selected:&str)->String{
    let cfg=&d["settings"]["dashboardArt"];
    let (who,comp)=person(d,selected);
    let active=&d["playSessions"]["active"];
    let zone=val(active,"zone").trim().to_lowercase();
    let mut keys=vec![scope(&who,&comp),scope(&who,"")];
    if cfg["zones"]==true && !zone.is_empty() && (selected.is_empty() || active["character"]==selected){
        keys.push(format!("zone:{zone}"));
    }
    keys.into_iter().find(|k|k!="default" && cfg["art"][k].is_object()).unwrap_or_else(||"default".into())
}
fn source<'a>(spec:&'a Value)->Option<&'a str>{
    match val(spec,"kind") {
        "blackwood"=>Some("blackwood"),
        "local"=>Some(val(spec,"bannerJpeg")),
        "companion"=>Some(val(spec,"source")),
        _=>None
    }
}
fn make_handle(im:DynamicImage)->Handle{
    let data=im.into_rgba8();
    Handle::from_rgba(data.width(),data.height(),data.into_raw())
}
impl Cache{
    pub fn images(&self,d:&Value,spec:&Value,blur:u64)->Pictures{
        let Some(src)=source(spec) else{return Pictures::default()};
        let crop=banner::crop(spec);
        let local=spec["kind"]=="local";
        let c=if local{None}else{rows(d,"companions").iter().find(|c|c["id"]==src)};
        let tag=if local {val(spec,"stamp")}else{src};
        let weapon=c.map(crate::companions::current_weapon).unwrap_or_default();
        let banner=c.map(|v|val(v,"bannerMode")).unwrap_or_default();
        let key=format!("{}:{tag}:{banner}:{weapon}:{crop:?}:{blur}",val(spec,"kind"));
        let mut entry=self.0.borrow_mut();
        if let Some((id,pic))=entry.as_ref(){if *id==key{return pic.clone()}}
        let decoded=match val(spec,"kind"){
            "blackwood"=>image::load_from_memory(include_bytes!("../assets/blackwood.webp")).ok(),
            "local" if src.len()<=4_000_000=>STANDARD.decode(src).ok().and_then(|bytes|crate::companions::decode(&bytes).ok()),
            "companion"=>c.and_then(banner::landscape),
            _=>None,
        };
        let Some(im)=decoded else{return Pictures::default()};
        let [z,x,y]=crop;
        let w=(im.width()*100/u32::from(z)).max(1);
        let h=(im.height()*100/u32::from(z)).max(1);
        let im=im.crop_imm((im.width()-w)*u32::from(x)/100,(im.height()-h)*u32::from(y)/100,w,h);
        let soft=if blur>0{
            let scaled=im.thumbnail(480,320);
            Some(make_handle(scaled.blur(blur as f32*0.32)))
        }else{None};
        let pic=Pictures{sharp:Some(make_handle(im)),soft};
        *entry=Some((key,pic.clone()));
        pic
    }
}
#[derive(Debug,Clone,Copy,Default,PartialEq)]
pub struct BoxPos {pub x:f32,pub y:f32,pub w:f32,pub h:f32}
impl BoxPos {
    fn hits(self,b:Self)->bool{
        self.x<b.x+b.w+8. && self.x+self.w+8.>b.x && self.y<b.y+b.h+8. && self.y+self.h+8.>b.y
    }
    pub fn fit(mut self,w:f32,h:f32)->Self{
        let (w,h)=(w.max(0.),h.max(0.));
        self.w=self.w.clamp(304_f32.min(w),w);
        self.h=self.h.clamp(166_f32.min(h),h);
        self.x=self.x.clamp(0.,(w-self.w).max(0.));
        self.y=self.y.clamp(0.,(h-self.h).max(0.));
        self
    }
    fn saved(self,w:f32,h:f32)->Value{
        json!({"x":self.x/(w-self.w).max(1.),"y":self.y/(h-self.h).max(1.),"w":self.w,"h":self.h})
    }
}
pub fn position(key:&str,raw:&Value,w:f32,h:f32)->BoxPos{
    let read=|k:&str,v:f32|raw[k].as_f64().filter(|n|n.is_finite()).map(|n|n as f32).unwrap_or(v);
    let width=read("w",(w*0.29).clamp(306.,392.));
    let height=read("h",match key{"daily_reset"=>178.,"economy"=>226.,"session"=>200.,"pinned_daily"=>328.,_=>260.});
    BoxPos{x:read("x",if matches!(key,"economy"|"session"){1.}else{0.})*(w-width),
        y:read("y",match key{"session"=>1.,"pinned_daily"=>194./(h-height).max(1.),_=>0.})*(h-height),
        w:width,h:height}.fit(w,h)
}
// Resolve temporary collisions without changing stored preferences.
pub fn place(desired:BoxPos,used:&[BoxPos],width:f32,overlap:bool)->BoxPos{
    if overlap || !used.iter().any(|b|desired.hits(*b)){return desired}
    let mut ys=vec![0.];
    let mut xs=vec![0.,desired.x,width-desired.w];
    for b in used{ys.push(b.y+b.h+12.);xs.push(b.x+b.w+12.)}
    ys.sort_by(f32::total_cmp);
    for y in ys{for &x in &xs{
        let candidate=BoxPos{x,y,..desired};
        if x>=0. && x+desired.w<=width && !used.iter().any(|b|candidate.hits(*b)){return candidate}
    }}
    BoxPos{y:used.iter().map(|b|b.y+b.h+12.).fold(0.,f32::max),..desired}
}
#[derive(Debug,Clone)]
pub struct Grip {pub key:String,pub origin:BoxPos,pub resize:bool,pub width:f32,pub height:f32,pub others:Vec<BoxPos>,pub page:String}
pub struct Drag {pub grip:Grip,pub start:Point,pub preview:BoxPos}
#[derive(Default)]
pub struct State {
    pub cache:Cache,pub editor:Option<Value>,pub scope:String,pub widget:String,
    pub maximized:bool,pub cursor:Point,pub drag:Option<Drag>,pub undo:Option<(String,Value)>,
    pub list:bool,pub reset:bool,pub fallback:bool,
}
pub fn layout_key(d:&Value,who:&str,max:bool)->String{
    let cfg=&d["settings"]["dashboardArt"];
    let mut key=if max{"maximized"}else{"restored"}.to_owned();
    if cfg["perScene"]==true{key.push_str(&current(d,who))}
    key
}
pub fn shown(page:&Value,key:&str)->bool{
    page["visible"][key].as_bool().unwrap_or(matches!(key,"daily_reset"|"pinned_daily"|"economy"|"session"))
}
#[derive(Debug,Clone)]
pub enum Action {
    Settings,Close,Apply,Scope(String),Art(String,String),Import,Remove,Config(&'static str,Value),
    Crop(&'static str,u16),Widget(String),Opacity(Option<u16>),Defaults,
    Free(bool),ToggleList,ToggleFallback,Flag(&'static str,bool),Visible(String,bool),Lock(String,bool),
    Grab(Grip),Undo,CancelReset,Reset(bool),Maximized(bool)
}
impl App {
    pub fn scene_move(&mut self,p:Point){
        let st=&mut self.scenery;
        st.cursor=p;
        let Some(drag)=st.drag.as_mut() else{return};
        let g=&drag.grip;
        let cfg=&self.reference.data["settings"]["dashboardArt"];
        let snap=|x:f32|if cfg["snap"]!=false{(x/12.).round()*12.}else{x};
        let mut b=g.origin;
        let delta=p-drag.start;
        if g.resize{b.w=snap(b.w+delta.x).min(g.width-b.x);b.h=snap(b.h+delta.y).min(g.height-b.y)}
        else{b.x=snap(b.x+delta.x);b.y=snap(b.y+delta.y)}
        b=b.fit(g.width,g.height);
        if cfg["overlap"]==true || !g.others.iter().any(|o|b.hits(*o)){drag.preview=b}
    }
    pub fn scene_release(&mut self){
        let Some(drag)=self.scenery.drag.take() else{return};
        let g=drag.grip;
        if drag.preview==g.origin{return}
        let mut next=self.reference.data.clone();
        let layout=&mut next["settings"]["freeBoards"][&g.page];
        let old=layout.clone();
        let stored_height=(self.window_height-270.).max(540.);
        layout["positions"][&g.key]=drag.preview.saved(g.width,stored_height);
        match self.store.write_workspace(&mut self.reference,next,false){
            Ok(())=>self.scenery.undo=Some((g.page,old)),
            Err(e)=>self.store.notice=e,
        }
    }
    pub fn scene_update(&mut self,a:Action)->Task<Msg>{
        use Action::*;
        let top=||scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START);
        if let Maximized(max)=a{if self.scenery.maximized!=max{self.scenery.drag=None;self.scenery.reset=false;}self.scenery.maximized=max;return Task::none()}
        if !self.store.native || !matches!(self.page,0|13){return Task::none()}
        self.store.notice.clear();
        let st=&mut self.scenery;
        let d=&self.reference.data;
        let page=layout_key(d,&self.tasks.who,st.maximized);
        match a {
            Settings=>{
                st.editor=Some(d["settings"]["dashboardArt"].as_object().cloned().map(Value::Object).unwrap_or(json!({})));
                st.scope=current(d,&self.tasks.who);
                st.widget="daily_reset".into();
                return top()
            }
            Close=>{st.editor=None;return top()}
            Grab(g) if self.dashboard_customizing=>{
                st.drag=Some(Drag{start:st.cursor,preview:g.origin,grip:g});
                return Task::none()
            }
            ToggleList=>{st.list=!st.list;return Task::none()}
            ToggleFallback=>{st.fallback=!st.fallback;return Task::none()}
            CancelReset=>{st.reset=false;return Task::none()}
            Reset(true)=>{st.reset=true;return Task::none()}
            Config(..)|Art(..)|Scope(_)|Crop(..)|Import|Remove|Widget(_)|Opacity(_)|Defaults=>{
                let Some(cfg)=st.editor.as_mut() else{return Task::none()};
                let key=st.scope.clone();
                match a {
                    Config(k,v)=>cfg[k]=v,
                    Scope(k)=>st.scope=k,
                    Widget(k)=>st.widget=k,
                    Opacity(v)=>cfg["opacityByWidget"][&st.widget]=json!(v),
                    Crop(k,x)=>cfg["art"][&key][k]=json!(x),
                    Art(kind,id)=>cfg["art"][&key]=json!({"kind":kind,"source":id}),
                    Import=>{
                        if let Some(path)=rfd::FileDialog::new().add_filter("Dashboard wallpaper",&["png","jpg","jpeg","webp"]).pick_file(){
                            match crate::data::bounded(&path,25<<20).map_err(|e|e.to_string()).and_then(|bytes|banner::import(&bytes)){
                                Ok(data)=>cfg["art"][&key]=json!({"kind":"local","bannerJpeg":data,"stamp":chrono::Utc::now().to_rfc3339()}),
                                Err(e)=>self.store.notice=e
                            }
                        }
                    }
                    Remove=>{if let Some(m)=cfg["art"].as_object_mut(){m.remove(&key);}}
                    Defaults=>{*cfg=json!({});st.scope="default".into();}
                    _=>{}
                }
                return Task::none()
            }
            _=>{}
        }
        let mut next=d.clone();
        let prefs=&mut next["settings"];
        let mut undo=None;
        match a{
            Apply=>if let Some(cfg)=&st.editor{prefs["dashboardArt"]=cfg.clone()}else{return Task::none()},
            Free(on)=>{prefs["freeDashboard"]=json!(on);st.fallback=false;st.list=false;}
            Flag(k,v)=>prefs["dashboardArt"][k]=json!(v),
            Visible(ref k,v) if dashboard::valid(k)=>prefs["freeBoards"][&page]["visible"][k]=json!(v),
            Lock(ref k,v) if dashboard::valid(k)=>prefs["freeBoards"][&page]["locked"][k]=json!(v),
            Undo=>if let Some((key,old))=&st.undo{
                if *key!=page{return Task::none()}
                prefs["freeBoards"][&page]=old.clone();
            },
            Reset(false) if st.reset=>{
                undo=Some((page.clone(),prefs["freeBoards"][&page].clone()));
                prefs["freeBoards"][&page]=json!({});st.reset=false;
            }
            _=>return Task::none(),
        }
        if let Err(e)=self.store.write_workspace(&mut self.reference,next,false){self.store.notice=e;return top()}
        if let Some(u)=undo{st.undo=Some(u)}
        if matches!(a,Undo|Lock(..)|Visible(..)){st.undo=None}
        if matches!(a,Apply){st.editor=None;return top()}
        Task::none()
    }
}

#[test]
fn reflow_preserves_saved_geometry(){
    let b=BoxPos{x:760.,y:340.,w:380.,h:260.};
    let saved=b.saved(1140.,600.);
    let small=position("session",&saved,640.,540.);
    assert!(small.x>=0. && small.x+small.w<=640. && small.y+small.h<=540.);
    assert_eq!(position("session",&saved,1140.,600.),b);
    let other=place(small,&[small],640.,false);
    assert!(!other.hits(small));
    assert_eq!(place(small,&[small],640.,true),small);
    let tiny=position("session",&saved,282.,141.);
    assert_eq!((tiny.x,tiny.y,tiny.w,tiny.h),(0.,0.,282.,141.));
    assert_eq!(position("session",&saved,1140.,600.),b);
}
