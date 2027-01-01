//! Compact Mode shares the active workspace. Layouts only store presentation.
use crate::{App,Msg,session};
use iced::{Point,Size,Task,window,widget::text_editor};
use serde::{Serialize,Deserialize};
use serde_json::{Value,json};

pub const PRESETS:[&str;5]=["Daily Routine","Companion Testing","Gold Farming","Exploration","To-do List"];
// Append only. Saved layouts reference these stable indices.
pub const WIDGETS:[(&str,usize);13]=[
    ("Today’s Session",0),("Dailies",2),("Companion Dailies",14),("Weeklies",3),
    ("Long-term Goals",4),("My Checklist",1),("Economy",11),("Gold Goals",11),
    ("Research",9),("Companion",6),("Stopwatch",15),("Quick Notes",12),("Reset Timers",2)
];
#[derive(Clone,Serialize,Deserialize)]
pub struct Layout {
    pub shown:Vec<usize>, pub closed:Vec<usize>,pub glass:bool,pub opacity:u16,
}
impl Layout {
    pub fn preset(i:usize)->Self{
        let shown=match i{
            1=>vec![0,9,10,2,11],
            2=>vec![6,7,10,5,11,0],
            3=>vec![4,5,9,11,10,0],
            4=>vec![5,1,2,3,4],
            _=>vec![0,1,2,5,8,12,3],
        };
        Self{shown,closed:vec![],glass:false,opacity:76}
    }
    pub fn read(d:&Value,i:usize)->Self{
        let mut l:Self=serde_json::from_value(d["settings"]["compactLayouts"][i.to_string()].clone())
            .unwrap_or_else(|_|Self::preset(i));
        let mut seen=[false;WIDGETS.len()];
        l.shown.retain(|&n|n<seen.len() && !std::mem::replace(&mut seen[n],true));
        l.opacity=l.opacity.clamp(40,96);
        if l.shown.is_empty(){return Self::preset(i)}
        l
    }
    fn shift(&mut self,id:usize,target:usize){
        if let (Some(a),Some(b))=(self.shown.iter().position(|&v|v==id),self.shown.iter().position(|&v|v==target)){
            self.shown.remove(a);self.shown.insert(b,id);
        }
    }
}
pub fn selected(data:&Value)->usize{
    let settings=&data["settings"];
    let fallback=if settings["compactLayouts"]["0"].is_object(){0}else{4};
    settings["compactLayout"].as_u64().filter(|&n|n<PRESETS.len() as u64).map(|n|n as usize).unwrap_or(fallback)
}
#[derive(Default)]
pub struct State{
    pub full:Option<Size>,pub position:Option<Point>,pub maximized:bool,
    pub folded:bool,pub pinned:bool,pub expanded:Option<Size>,pub location:Option<Point>,
    pub draft:Option<Layout>,pub dragging:Option<usize>,pub over:Option<usize>,
    pub watch:session::Clock,pub quick:std::cell::OnceCell<text_editor::Content>,
    pub completed:[bool;WIDGETS.len()],
    pub entering:bool,pub restoring:Option<(Size,bool)>,
}
#[derive(Clone,Debug)]
pub enum Action{
    Open,Unmaximize,Capture,Measured(Size,Option<Point>,bool),Enter(Option<Point>,bool),Full,Fold,Pin(bool),Record,Plan,
    Moved(Point),Settle,Choose(usize),Customize,Save,Cancel,Defaults,Toggle(usize),Collapse(usize),
    Drag(usize),Hover(usize),DropWidget(bool),Shift(usize,usize),Glass(bool),Opacity(u16),
    Ledger,ShowCompleted(usize,bool),Watch(session::Control),Quick(text_editor::Action)
}
fn measure(max:bool)->Task<Msg>{
    window::get_latest().and_then(move|id|window::get_size(id).then(move|size|
        window::get_position(id).map(move|pos|Msg::Pocket(Action::Measured(size,pos,max)))))
}
impl App {
    pub fn pocket_update(&mut self,a:Action)->Task<Msg>{
        use Action::*;
        if let Settle=a{
            if let Some((size,max))=self.pocket.restoring.take(){
                return window::get_latest().and_then(move|id|if max{window::maximize(id,true)}else{window::resize(id,size)})
            }
            return Task::none()
        }
        if self.page!=0 || !self.store.native || self.setup.is_some() || self.dashboard_customizing ||
            self.scenery.editor.is_some() || self.play.draft.is_some() || self.play.recap.is_some(){return Task::none()}
        let st=&mut self.pocket;
        let d=&self.reference.data;
        let idx=selected(d);
        let top=||iced::widget::scrollable::snap_to(iced::widget::scrollable::Id::new("main"),iced::widget::scrollable::RelativeOffset::START);
        if st.full.is_none(){
            match a{
                Open if !st.entering=>{
                    st.restoring=None;
                    return window::get_latest().and_then(|id|window::get_maximized(id).then(|max|
                        if max{Task::done(Msg::Pocket(Unmaximize))}else{measure(false)}))
                }
                Unmaximize=>{
                    // Wait for the compositor to restore the normal window before sampling its bounds.
                    st.entering=true;
                    return window::get_latest().and_then(|id|window::maximize(id,false))
                }
                Capture if st.entering=>{st.entering=false;return measure(true)}
                Measured(_,pos,max)|Enter(pos,max)=>{
                    let full=if let Measured(size,..)=a{size}else{Size::new(self.window_width,self.window_height)};
                    st.full=Some(full);st.position=pos;st.maximized=max;st.folded=false;st.quick=Default::default();
                    let saved=&d["settings"]["compactWindow"];
                    let size=st.expanded.or_else(||serde_json::from_value::<[f32;2]>(saved["size"].clone()).ok()
                        .map(|[w,h]|Size::new(w.clamp(360.,1600.),h.clamp(164.,1800.)))).unwrap_or(Size::new(410.,620.));
                    let dest=serde_json::from_value::<[f32;2]>(saved["position"].clone()).ok()
                        .map(|[x,y]|Point::new(x,y)).filter(|_|pos.is_some());
                    st.location=dest;
                    return window::get_latest().and_then(move|id|{
                        let t=window::resize(id,size);
                        if let Some(p)=dest{t.chain(window::move_to(id,p))}else{t}
                    })
                }
                _=>return Task::none(),
            }
        }
        match a{
            ShowCompleted(n,on)=>{
                if let Some(selected)=st.completed.get_mut(n){*selected=on}
                Task::none()
            }
            Full|Record|Plan|Ledger=>{
                let size=st.full.take().unwrap();
                let max=st.maximized;
                let pos=st.position;
                if !st.folded && !self.scenery.maximized && (self.window_width!=size.width || self.window_height!=size.height){
                    st.expanded=Some(Size::new(self.window_width,self.window_height))
                }
                st.folded=false;st.pinned=false;st.draft=None;st.dragging=None;st.over=None;
                // Lay out the full screen against its saved size during the native resize.
                self.window_width=size.width;
                self.window_height=size.height;
                st.restoring=Some((size,max));
                if let Some(saved)=st.expanded{
                    let mut data=d.clone();
                    data["settings"]["compactWindow"]=json!({"size":[saved.width,saved.height],"position":st.location.map(|p|[p.x,p.y])});
                    if data!=*d{
                        if let Err(e)=self.store.write_workspace(&mut self.reference,data,false){self.store.notice=e}
                    }
                }
                let restore=window::get_latest().and_then(move|id|{
                    let mut t=window::change_level(id,window::Level::Normal).chain(window::maximize(id,false)).chain(window::resize(id,size));
                    if let Some(p)=pos{t=t.chain(window::move_to(id,p))}
                    t
                });
                match a{
                    Ledger=>{
                        self.economy.history=false;
                        restore.chain(Task::done(Msg::Page(11)))
                    }
                    Record=>restore.chain(self.session_update(session::Action::Test)),
                    Plan=>restore.chain(self.session_update(session::Action::Open(true))),
                    _=>restore,
                }
            }
            Moved(p)=>{if !st.folded{st.location=Some(p)}Task::none()}
            Pin(on)=>{
                st.pinned=on;
                window::get_latest().and_then(move|id|window::change_level(id,if on{window::Level::AlwaysOnTop}else{window::Level::Normal}))
            }
            Fold=>{
                st.folded=!st.folded;
                let size=if st.folded{
                    st.expanded=Some(Size::new(self.window_width,self.window_height));
                    Size::new(self.window_width.clamp(360.,520.),164.)
                }else{st.expanded.unwrap_or(Size::new(410.,620.))};
                window::get_latest().and_then(move|id|window::maximize(id,false).chain(window::resize(id,size))).chain(top())
            }
            Watch(ctrl)=>{st.watch.change(ctrl);Task::none()}
            Customize=>{st.draft=Some(Layout::read(d,idx));top()}
            Cancel=>{st.draft=None;st.dragging=None;st.over=None;top()}
            Defaults=>{st.draft=Some(Layout::preset(idx));top()}
            Save|Choose(_)|Collapse(_)|Quick(_)=>{
                let mut data=d.clone();
                let cfg=&mut data["settings"];
                let quiet=matches!(a,Quick(_)|Collapse(_));
                match a{
                    Quick(edit)=>{
                        let value=cfg["compactNotes"].as_str().unwrap_or_default();
                        st.quick.get_or_init(||text_editor::Content::with_text(value));
                        let editor=st.quick.get_mut().unwrap();
                        editor.perform(edit);
                        let next=editor.lines().map(|l|l.to_string()).collect::<Vec<_>>().join("\n");
                        if next==value{return Task::none()}
                        cfg["compactNotes"]=json!(next);
                    }
                    Choose(i) if i<PRESETS.len()=>cfg["compactLayout"]=json!(i),
                    Save|Collapse(_)=>{
                        let mut layout=if matches!(a,Save){
                            let Some(l)=st.draft.clone() else{return Task::none()};
                            if l.shown.is_empty(){self.store.notice="Choose at least one widget.".into();return top()}
                            l
                        }else{Layout::read(d,idx)};
                        if let Collapse(n)=a{
                            if layout.closed.contains(&n){layout.closed.retain(|&v|v!=n)}else{layout.closed.push(n)}
                        }
                        if !cfg["compactLayouts"].is_object(){cfg["compactLayouts"]=json!({})}
                        cfg["compactLayouts"][idx.to_string()]=json!(layout);
                    }
                    _=>return Task::none(),
                }
                if let Err(e)=self.store.write_workspace(&mut self.reference,data,!quiet){self.store.notice=e;return top()}
                self.store.notice.clear();
                if quiet{Task::none()}else{st.draft=None;st.dragging=None;st.over=None;top()}
            }
            _=>{
                let Some(layout)=&mut st.draft else{return Task::none()};
                match a{
                    Toggle(n) if n<WIDGETS.len()=>{
                        if layout.shown.contains(&n){layout.shown.retain(|&x|x!=n)}
                        else{layout.shown.push(n);layout.closed.retain(|&x|x!=n)}
                    }
                    Shift(n,m)=>layout.shift(n,m),
                    Drag(n)=>{st.dragging=Some(n);st.over=None}
                    Hover(n) if st.dragging.is_some()=>st.over=Some(n),
                    DropWidget(ok)=>if let (Some(n),Some(m))=(st.dragging.take(),st.over.take()){if ok{layout.shift(n,m)}},
                    Glass(v)=>layout.glass=v,
                    Opacity(v)=>layout.opacity=v.clamp(40,96),
                    _=>{}
                }
                Task::none()
            }
        }
    }
}
