//! Compact Mode retains the same workspace, activity links and clocks.
use crate::{App,Msg,session};
use iced::{Point,Size,Task,window};
#[derive(Default)]
pub struct State{
    pub full:Option<Size>,pub position:Option<Point>,pub maximized:bool,
    pub folded:bool,pub pinned:bool,pub checklist:bool,pub expanded:Option<Size>,
}
#[derive(Clone,Debug)]
pub enum Action{
    Open,Enter(Option<Point>,bool),Full,Fold,Pin(bool),Checklist,Record,Plan
}
impl App {
    pub fn pocket_update(&mut self,a:Action)->Task<Msg>{
        use Action::*;
        if self.page!=0 || !self.store.native || self.setup.is_some() || self.dashboard_customizing ||
            self.scenery.editor.is_some() || self.play.draft.is_some() || self.play.recap.is_some(){return Task::none()}
        let st=&mut self.pocket;
        if st.full.is_none(){
            match a{
                Open=>return window::get_latest().and_then(|id|window::get_maximized(id).then(move|max|
                    window::get_position(id).map(move|pos|Msg::Pocket(Enter(pos,max))))),
                Enter(pos,max)=>{
                    st.full=Some(Size::new(self.window_width,self.window_height));
                    st.position=pos;st.maximized=max;st.folded=false;
                    let size=st.expanded.unwrap_or(Size::new(410.,620.));
                    return window::get_latest().and_then(move|id|window::maximize(id,false).chain(window::resize(id,size)));
                }
                _=>return Task::none(),
            }
        }
        match a{
            Full|Record|Plan=>{
                let size=st.full.take().unwrap();
                let max=st.maximized;
                let pos=st.position;
                if !st.folded && self.window_width<900.{st.expanded=Some(Size::new(self.window_width,self.window_height))}
                st.folded=false;st.pinned=false;
                let restore=window::get_latest().and_then(move|id|{
                    let mut t=window::change_level(id,window::Level::Normal).chain(window::maximize(id,false));
                    if !max{t=t.chain(window::resize(id,size))}
                    if let Some(p)=pos{t=t.chain(window::move_to(id,p))}
                    if max{t=t.chain(window::maximize(id,true))}
                    t
                });
                match a{
                    Record=>restore.chain(self.session_update(session::Action::Test)),
                    Plan=>restore.chain(self.session_update(session::Action::Open(true))),
                    _=>restore,
                }
            }
            Pin(on)=>{
                st.pinned=on;
                window::get_latest().and_then(move|id|window::change_level(id,if on{window::Level::AlwaysOnTop}else{window::Level::Normal}))
            }
            Checklist=>{st.checklist=!st.checklist;Task::none()}
            Fold=>{
                st.folded=!st.folded;
                let size=if st.folded{
                    st.expanded=Some(Size::new(self.window_width,self.window_height));
                    Size::new(self.window_width.clamp(360.,520.),164.)
                }else{st.expanded.unwrap_or(Size::new(410.,620.))};
                window::get_latest().and_then(move|id|window::maximize(id,false).chain(window::resize(id,size)))
            }
            _=>Task::none(),
        }
    }
}
