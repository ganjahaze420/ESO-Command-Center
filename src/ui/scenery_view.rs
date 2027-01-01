use super::*;
use crate::{scenery::{self,Action::*,number,BoxPos,Grip},dashboard as dash,dashboard_layout::Masonry,typography::label as text};
use iced::widget::{column,slider,mouse_area,Space};
use serde_json::json;
use Msg::Scene as send;

thread_local! { pub(super) static FLAT:std::cell::Cell<bool>=const{std::cell::Cell::new(false)}; }
fn command(name:&'static str,a:scenery::Action)->El<'static>{card_action(name,send(a))}
fn config(name:&'static str,k:&'static str,cfg:&Value,default:bool)->El<'static>{
    crate::keys::checkbox(name,cfg[k].as_bool().unwrap_or(default)).on_toggle(move|x|send(Config(k,json!(x)))).into()
}
fn range(name:&str,start:u16,end:u16,value:u16,change:impl Fn(u16)->scenery::Action+'static)->El<'static>{
    row![text(format!("{name}   {value}")).width(210),slider(start..=end,value,move|x|send(change(x)))]
        .spacing(12).align_y(Alignment::Center).into()
}
#[derive(Clone,PartialEq,Eq)]
struct OptionRow(String,String);
impl std::fmt::Display for OptionRow {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(&self.1)}
}
fn choices(items:Vec<OptionRow>,key:&str,cb:impl Fn(String)->scenery::Action+'static)->El<'static>{
    let item=items.iter().find(|x|x.0==key).cloned();
    crate::keys::picker(items,item,move|x|send(cb(x.0))).width(Fill).padding(8).into()
}
pub(super) fn wallpaper(app:&App)->scenery::Pictures{
    let d=&app.reference.data;
    let cfg=&d["settings"]["dashboardArt"];
    let key=scenery::current(d,&app.tasks.who);
    let spec=&cfg["art"][&key];
    let blur=if cfg["glass"]==true{number(cfg,"blur",10,0,28)}else{0};
    let pic=app.scenery.cache.images(d,spec,blur);
    if pic.sharp.is_none() && spec["kind"]!="classic" && key!="default" {
        app.scenery.cache.images(d,&cfg["art"]["default"],blur)
    }else{pic}
}
pub(super) fn glass<'a>(app:&App,key:&str,pic:&scenery::Pictures,child:El<'a>)->El<'a>{
    let cfg=&app.reference.data["settings"]["dashboardArt"];
    if cfg["glass"]!=true{return child}
    let rail=cfg["rail"]==true;
    Masonry::panel(child,crate::dashboard_layout::Glass{
        blur:pic.soft.clone(),dim:if pic.soft.is_some(){number(cfg,"dim",28,0,85) as f32/100.}else{0.},
        opacity:number(&cfg["opacityByWidget"],key,number(cfg,"opacity",65,35,96),35,96) as f32/100.,
        edge:cfg["edge"]!=false,shadow:cfg["shadow"]!=false,
        width:app.window_width-if rail{0.}else{SIDEBAR},height:app.window_height,rail,
    }).into()
}
impl App {
    pub(super) fn art_settings(&self,cfg:&Value)->El<'static>{
        let d=&self.reference.data;
        let st=&self.scenery;
        let spec=&cfg["art"][&st.scope];
        let mut scopes=vec![OptionRow("default".into(),"Default Dashboard".into())];
        let mut companions=vec![];
        for c in self.reference.rows("companions"){
            companions.push(OptionRow(s(c,"id").into(),s(c,"name").into()));
        }
        for c in self.reference.rows("characters"){
            let id=s(c,"id");
            scopes.push(OptionRow(scenery::scope(id,""),s(c,"name").into()));
            for who in &companions{
                scopes.push(OptionRow(scenery::scope(id,&who.0),format!("{} · {}",s(c,"name"),who.1)));
            }
        }
        for zone in ["Blackwood","Shadowfen","Murkmire","Western Skyrim","Vvardenfell","Summerset","Northern Elsweyr","Auridon"]{
            scopes.push(OptionRow(format!("zone:{}",zone.to_lowercase()),format!("Zone · {zone}")));
        }
        let zone=s(&d["playSessions"]["active"],"zone").trim();
        if !zone.is_empty() && !scopes.iter().any(|o|o.0==format!("zone:{}",zone.to_lowercase())){
            scopes.push(OptionRow(format!("zone:{}",zone.to_lowercase()),format!("Zone · {zone}")));
        }
        let mut body=column![
            row![widget_heading("Dashboard Appearance"),horizontal_space(),command("Cancel",Close),command("Apply",Apply)].spacing(12).align_y(Alignment::Center),
            text("Wallpaper assignment").style(appearance::paint(GOLD)),
            choices(scopes,&st.scope,Scope),
            text("Uses the active session pair first, then the selected character, session zone if enabled, and finally the default. A character filter overrides the session character.").size(14),
            config("Match the active session zone","zones",cfg,false),
            config("Separate Freeform positions for each assignment","perScene",cfg,false),
            row![command("Classic",Art("classic".into(),String::new())),command("Blackwood",Art("blackwood".into(),String::new())),
                command("Import image",Import),command("Clear assignment",Remove)].spacing(10).wrap(),
            text("Or choose companion artwork").style(appearance::paint(GOLD)),
            choices(companions,s(spec,"source"),|id|Art("companion".into(),id))
        ].spacing(12);
        let blur=number(cfg,"blur",10,0,28);
        let pic=st.cache.images(d,spec,blur);
        let dim=number(cfg,"dim",28,0,85);
        if let Some(handle)=pic.sharp {
            let opacity=number(cfg,"opacity",65,35,96) as f32/100.;
            let glass=cfg["glass"]==true;
            let sample=container(column![widget_heading("Dashboard preview"),text("Total gold").style(appearance::paint(GOLD)),
                text(crate::economy::display(crate::economy::balances(d).total())).size(24)].spacing(6))
                .padding(16).style(move |theme|{
                    let mut style=surface(theme,PANEL,GOLD);
                    let mut color=appearance::palette(theme).panel;
                    if glass{color.a=opacity}
                    style.background=Some(color.into());style
                });
            body=body.push(iced::widget::stack![
                image(handle).width(Fill).height(230).content_fit(iced::ContentFit::Cover),
                shade(dim),container(sample).padding(20)
            ].height(230).width(Fill));
            let [z,x,y]=crate::companions::banner::crop(spec);
            body=body.push(range("Zoom %",100,300,z,|n|Crop("bannerZoom",n)))
                .push(range("Horizontal focus",0,100,x,|n|Crop("bannerX",n)))
                .push(range("Vertical focus",0,100,y,|n|Crop("bannerY",n)));
        }else{
            body=body.push(text(match s(spec,"kind"){
                "classic"=>"Classic solid background.",
                ""=>"No image assigned. Uses the next available background.",
                _=>"Image unavailable. Choose another image or clear this assignment."
            }));
        }
        let options=dash::WIDGETS.iter().map(|x|OptionRow(x.0.into(),x.1.into())).collect();
        let opacity=number(cfg,"opacity",65,35,96);
        let custom=number(&cfg["opacityByWidget"],&st.widget,opacity,35,96);
        body=body.push(range("Wallpaper dimming %",0,85,dim as u16,|v|Config("dim",json!(v))))
            .push(iced::widget::horizontal_rule(1))
            .push(config("Glass mode","glass",cfg,false))
            .push(range("Panel opacity %",35,96,opacity as u16,|v|Config("opacity",json!(v))))
            .push(range("Blur strength",0,28,blur as u16,|v|Config("blur",json!(v))))
            .push(config("Gold edge highlights","edge",cfg,true))
            .push(config("Panel shadows","shadow",cfg,true))
            .push(config("Translucent Dashboard sidebar","rail",cfg,false))
            .push(config("Hide empty widgets","hideEmpty",cfg,false))
            .push(widget_heading("Individual panel opacity"))
            .push(choices(options,&st.widget,Widget))
            .push(range("Selected widget %",35,96,custom as u16,|v|Opacity(Some(v))))
            .push(command("Use global opacity",Opacity(None)))
            .push(row![command("Restore appearance defaults",Defaults),horizontal_space(),command("Cancel",Close),command("Apply",Apply)].spacing(10));
        card(body)
    }
}
pub(super) fn shade(dim:u64)->El<'static>{
    container(Space::new(Fill,Fill)).width(Fill).height(Fill).style(move|theme|{
        let mut color=if appearance::palette(theme).light(){Color::WHITE}else{Color::BLACK};
        color.a=dim as f32/100.;
        container::Style{background:Some(color.into()),..Default::default()}
    }).into()
}

impl App {
    pub(super) fn free_controls(&self)->El<'static>{
        let st=&self.scenery;
        let d=&self.reference.data;
        let key=scenery::layout_key(d,&self.tasks.who,st.maximized);
        let page=&d["settings"]["freeBoards"][&key];
        let cfg=&d["settings"]["dashboardArt"];
        let mut tools=row![
            command(if st.list{"Hide widgets"}else{"Widgets"},ToggleList),
            crate::keys::checkbox("Snap",cfg["snap"]!=false).on_toggle(|v|send(Flag("snap",v))),
            crate::keys::checkbox("Allow overlap",cfg["overlap"]==true).on_toggle(|v|send(Flag("overlap",v)))
        ].align_y(Alignment::Center).spacing(14);
        if st.undo.as_ref().is_some_and(|x|x.0==key){tools=tools.push(command("Undo",Undo))}
        tools=tools.push(command("Reset layout",Reset(true)));
        let mut panel=column![tools.wrap(),text(if st.fallback{"Return to layout to move or resize panels."}else if st.maximized{"Maximized layout   ·   Drag headers to move, corners to resize. Esc cancels."}else{"Restored layout   ·   Drag headers to move, corners to resize. Esc cancels."}).size(14)].spacing(10);
        if st.reset{panel=panel.push(row![text("Reset this layout?"),command("Cancel",CancelReset),command("Reset",Reset(false))].spacing(12))}
        if st.list{
            for &(k,name,_) in &dash::WIDGETS{
                if dash::section_hidden(&d["settings"],k){continue}
                panel=panel.push(row![
                    crate::keys::checkbox(name,scenery::shown(page,k)).on_toggle(move|v|send(Visible(k.into(),v))),
                    horizontal_space(),
                    crate::keys::checkbox("Locked",page["locked"][k]==true).on_toggle(move|v|send(Lock(k.into(),v)))
                ].spacing(12));
            }
        }
        card(panel)
    }
    pub(super) fn free_board<'a>(&'a self,widgets:Vec<(&str,El<'a>)>,pic:&scenery::Pictures)->El<'a>{
        let st=&self.scenery;
        let d=&self.reference.data;
        let prefs=&d["settings"];
        let key=scenery::layout_key(d,&self.tasks.who,st.maximized);
        let page=&prefs["freeBoards"][&key];
        let w=((if self.window_width<940.{680.}else{self.window_width-SIDEBAR})-(if self.compact(){32.}else{64.})-12.).max(304.);
        let h=(self.window_height-270.).max(540.);
        let mut used:Vec<BoxPos>=vec![];
        let mut cards=vec![];
        let mut list=Column::new().spacing(14);
        for (k,widget) in widgets{
            if !scenery::shown(page,k)||dash::section_hidden(prefs,k){continue}
            if st.fallback {list=list.push(glass(self,k,pic,widget));continue}
            let desired=scenery::position(k,&page["positions"][k],w,h);
            let b=scenery::place(desired,&used,w,prefs["dashboardArt"]["overlap"]==true);
            used.push(b);
            cards.push((k,widget,b));
        }
        if st.fallback{return list.into()}
        let height=used.iter().map(|b|b.y+b.h).fold(h,f32::max);
        let mut items=vec![];
        for (i,(k,widget,b)) in cards.into_iter().enumerate(){
            let mut content:El<'a>=scrollable(container(widget).width(Fill)).height(Fill).width(Fill).into();
            if self.dashboard_customizing && page["locked"][k]!=true {
                let grip=Grip{key:k.into(),origin:b,resize:false,width:w,height,others:used.iter().enumerate().filter_map(|(j,t)|(j!=i).then_some(*t)).collect(),page:key.clone()};
                let name=dash::WIDGETS.iter().find(|v|v.0==k).map(|v|v.1).unwrap_or("Widget");
                let header=mouse_area(container(text(format!("⠿   {name}")).style(appearance::paint(GOLD))).padding(5).width(Fill))
                    .interaction(iced::mouse::Interaction::Grab).on_press(send(Grab(grip.clone())));
                let corner=mouse_area(container(text("Resize  ↘").style(appearance::paint(GOLD))).padding(5))
                    .interaction(iced::mouse::Interaction::ResizingDiagonallyDown).on_press(send(Grab(Grip{resize:true,..grip})));
                content=column![header,content,row![horizontal_space(),corner]].height(Fill).width(Fill).into();
            }
            let bounds=st.drag.as_ref().filter(|t|t.grip.key==k).map_or(b,|t|t.preview);
            items.push((bounds,glass(self,k,pic,content)));
        }
        Masonry::free(height,items,st.drag.is_some()).into()
    }
    pub(super) fn session_card(&self)->El<'static>{
        let mut body=column![widget_heading("Today’s Session")].spacing(8);
        let active=session::read(&self.reference.data).ok().and_then(|b|b.active);
        if let Some(mut p)=active{
            session::refresh(self,&mut p);
            let done=p.steps.iter().filter(|a|a.done).count();
            body=body.push(text(p.name)).push(text(format!("{done} of {} complete",p.steps.len())).size(14))
                .push(iced::widget::progress_bar(0.0..=p.steps.len().max(1) as f32,done as f32).height(10))
                .push(card_action("Resume session",Msg::Session(session::Action::Open(true))));
        }else{body=body.push(card_action("Start session",Msg::Session(session::Action::Open(true))))}
        card(body)
    }
    pub(super) fn populated(&self,k:&str)->bool{
        let d=&self.reference.data;
        match k{
            "adventure"=>!self.reference.rows("adventures").is_empty(),
            "session"=>d["playSessions"]["active"].is_object(),
            "personal"=>!self.planner.tasks.is_empty(),
            "roster"|"character"=>!self.reference.rows("characters").is_empty(),
            "pinned_daily"|"pinned_weekly"|"pinned_goals"|"checklist"=>{
                let kind=match k{"pinned_weekly"=>"weekly","pinned_goals"=>"goal",_=>"daily"};
                self.reference.rows("items").iter().any(|t|t["type"]==kind && (k=="checklist"||t["pinned"]==true) && !tasks::economy(t) && tasks::matches_character(t,&self.tasks.who))
            }
            "pinned_companion"|"companion_daily"=>crate::routines::board(d).is_ok_and(|b|b.iter().enumerate().any(|(i,c)|crate::routines::included(d,i) && if k=="pinned_companion"{!c.pins.is_empty()}else{!c.activities.is_empty()})),
            _=>true,
        }
    }
}
