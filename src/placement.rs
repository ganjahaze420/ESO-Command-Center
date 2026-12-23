use crate::{window, App, Msg, Size, Task};
use iced::Point;
use std::sync::OnceLock;

static START: OnceLock<Point> = OnceLock::new();
fn visible(point:Point, size:Size, monitor:Size)->Point {
    let bound=|x:f32,w:f32,max:f32| {
        let limit=(max-w).max(0.);
        if (0.0..=limit).contains(&x) {x} else {limit/2.}
    };
    Point::new(bound(point.x,size.width,monitor.width),bound(point.y,size.height,monitor.height))
}
fn restored(size:Size, monitor:Size)->Point {
    visible(START.get().copied().unwrap_or_default(),size,monitor)
}
const FILE:&str="placement-v1.json";
pub fn initial(app:&App)->(Size,window::Position){
    let default=(Size::new(1440.,900.),window::Position::Default);
    if app.maintenance.active() || app.store.path.as_os_str().is_empty(){return default}
    let file=app.store.path.with_file_name(FILE);
    if crate::platform::is_link(&file){return default}
    let Some([w,h,x,y])=crate::data::bounded(&file,256).ok()
        .and_then(|data|serde_json::from_slice::<[f32;4]>(&data).ok()) else {return default};
    if !app.privacy.active() && app.reference.data["settings"]["rememberWindow"]!=true {return default}
    let _=START.set(Point::new(x,y));
    (Size::new(w.clamp(900.,7680.),h.clamp(660.,4320.)),window::Position::SpecificWith(restored))
}
pub fn remember(app:&App,size:Size,pos:Option<Point>){
    let p=pos.unwrap_or(Point::new(-1.,-1.));
    if size.width<900. || size.height<660. {return}
    if let Ok(bytes)=serde_json::to_vec(&[size.width,size.height,p.x,p.y]){
        let _=crate::store::atomic(&app.store.path.with_file_name(FILE),&bytes);
    }
}
impl App {
    pub fn finish_exit(&self,id:window::Id)->Task<Msg>{
        if !self.store.native || self.store.blocked || self.reference.data["settings"]["rememberWindow"]!=true ||
            self.editor.as_ref().is_some_and(|ed|ed.focused()) {return window::close(id)}
        window::get_maximized(id).then(move |max| {
            if max {return window::close(id)}
            window::get_size(id).then(move |size|window::get_position(id).map(move |pos|Msg::Remember(id,size,pos)))
        })
    }
}
#[test]
fn missing_monitor_repositions(){
    let s=Size::new(900.,660.);
    assert_eq!(visible(Point::new(2050.,-300.),s,Size::new(1200.,800.)),Point::new(150.,70.));
}
