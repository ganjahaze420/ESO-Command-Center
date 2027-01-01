use super::*;
use crate::session::{self, Action, Action::*, Plan,Control};
use crate::typography::{label as text,px};
use crate::journal::{arr,val};
use iced::widget::{column,progress_bar};
use Msg::Session as send;

fn selection(theme:&Theme,status:button::Status,current:bool)->button::Style{
    let palette=appearance::palette(theme);
    let mut style=button::text(theme,status);
    if current {
        style.text_color=palette.ink;
        style.background=Some(Color{a:0.19,..palette.accent}.into());
        style.border=Border{width:1.,color:palette.gold,radius:7.into()};
    }
    style
}
fn action(name:&'static str,a:Action)->El<'static>{card_action(name,send(a))}
fn delete_button(name:&'static str,a:Action)->El<'static>{
    crate::keys::button(crate::typography::button_text(name)).padding([8,12])
        .style(button::danger).on_press(send(a)).into()
}
fn primary(name:&'static str,a:Action)->El<'static>{
    crate::keys::button(crate::typography::button_text(name)).padding([10,18]).on_press(send(a)).into()
}
fn main_action(name:&'static str,a:Action)->El<'static>{
    crate::keys::button(container(crate::typography::button_text(name)).center_x(Fill))
        .width(Fill).padding(12).on_press(send(a)).into()
}
fn field(name:&'static str,k:&'static str,v:&str)->El<'static>{
    text_input(name,v).padding(10).on_input(move|x|send(Field(k,x))).into()
}
fn pick(name:&'static str,k:&'static str,id:&str,rows:&[Value])->El<'static>{
    let mut choices=vec![("".to_owned(),"None".to_owned())];
    choices.extend(rows.iter().map(|r|(val(&r["id"]),val(&r["name"]))));
    let names=choices.iter().enumerate().map(|(i,(_,x))|if i==0{x.clone()}else{format!("{i}. {x}")}).collect::<Vec<_>>();
    let current=choices.iter().position(|c|c.0==id).map(|i|names[i].clone()).or_else(||Some("Unavailable · choose again".to_owned()));
    let opts=names.clone();
    column![label(name),crate::keys::picker(opts,current,move |x|{
        let i=names.iter().position(|n|n==&x).unwrap_or(0);
        send(Field(k,choices[i].0.clone()))
    }).placeholder("Select").width(Fill).padding(9)].spacing(6).width(Fill).into()
}
pub(super) const SCENES:[(&str,&[u8]);56]=[
    ("Any zone",include_bytes!("../../assets/zones/any-zone.webp")),
    ("Alik'r Desert",include_bytes!("../../assets/zones/alikr-desert.webp")),
    ("Apocrypha",include_bytes!("../../assets/zones/apocrypha.webp")),
    ("Artaeum",include_bytes!("../../assets/zones/artaeum.webp")),
    ("Auridon",include_bytes!("../../assets/zones/auridon.webp")),
    ("Bal Foyen",include_bytes!("../../assets/zones/bal-foyen.webp")),
    ("Bangkorai",include_bytes!("../../assets/zones/bangkorai.webp")),
    ("Battlegrounds",include_bytes!("../../assets/zones/battlegrounds.webp")),
    ("Betnikh",include_bytes!("../../assets/zones/betnikh.webp")),
    ("Blackreach: Arkthzand Cavern",include_bytes!("../../assets/zones/blackreach-arkthzand-cavern.webp")),
    ("Blackreach: Greymoor Caverns",include_bytes!("../../assets/zones/blackreach-greymoor-caverns.webp")),
    ("Blackwood",include_bytes!("../../assets/zones/blackwood.webp")),
    ("Bleakrock Isle",include_bytes!("../../assets/zones/bleakrock-isle.webp")),
    ("Clockwork City",include_bytes!("../../assets/zones/clockwork-city.webp")),
    ("Coldharbour",include_bytes!("../../assets/zones/coldharbour.webp")),
    ("Craglorn",include_bytes!("../../assets/zones/craglorn.webp")),
    ("Cyrodiil",include_bytes!("../../assets/zones/cyrodiil.webp")),
    ("Deadlands",include_bytes!("../../assets/zones/deadlands.webp")),
    ("Deshaan",include_bytes!("../../assets/zones/deshaan.webp")),
    ("Eastmarch",include_bytes!("../../assets/zones/eastmarch.webp")),
    ("Eyevea",include_bytes!("../../assets/zones/eyevea.webp")),
    ("Fargrave",include_bytes!("../../assets/zones/fargrave.webp")),
    ("Galen and Y'ffelon",include_bytes!("../../assets/zones/galen-and-yffelon.webp")),
    ("Glenumbra",include_bytes!("../../assets/zones/glenumbra.webp")),
    ("Gold Coast",include_bytes!("../../assets/zones/gold-coast.webp")),
    ("Grahtwood",include_bytes!("../../assets/zones/grahtwood.webp")),
    ("Greenshade",include_bytes!("../../assets/zones/greenshade.webp")),
    ("Hew's Bane",include_bytes!("../../assets/zones/hews-bane.webp")),
    ("High Isle and Amenos",include_bytes!("../../assets/zones/high-isle-and-amenos.webp")),
    ("Imperial City",include_bytes!("../../assets/zones/imperial-city.webp")),
    ("Imperial Sewers",include_bytes!("../../assets/zones/imperial-sewers.webp")),
    ("Jerall Pass",include_bytes!("../../assets/zones/jerall-pass.webp")),
    ("Khenarthi's Roost",include_bytes!("../../assets/zones/khenarthis-roost.webp")),
    ("Malabal Tor",include_bytes!("../../assets/zones/malabal-tor.webp")),
    ("Murkmire",include_bytes!("../../assets/zones/murkmire.webp")),
    ("Northern Elsweyr",include_bytes!("../../assets/zones/elsweyr.webp")),
    ("Reaper's March",include_bytes!("../../assets/zones/reapers-march.webp")),
    ("Rivenspire",include_bytes!("../../assets/zones/rivenspire.webp")),
    ("Shadowfen",include_bytes!("../../assets/zones/shadowfen.webp")),
    ("Solstice",include_bytes!("../../assets/zones/solstice.webp")),
    ("Southern Elsweyr",include_bytes!("../../assets/zones/southern-elsweyr.webp")),
    ("Stonefalls",include_bytes!("../../assets/zones/stonefalls.webp")),
    ("Stormhaven",include_bytes!("../../assets/zones/stormhaven.webp")),
    ("Stros M'Kai",include_bytes!("../../assets/zones/stros-mkai.webp")),
    ("Summerset",include_bytes!("../../assets/zones/summerset.webp")),
    ("Telvanni Peninsula",include_bytes!("../../assets/zones/telvanni-peninsula.webp")),
    ("The Brass Fortress",include_bytes!("../../assets/zones/the-brass-fortress.webp")),
    ("The Earth Forge",include_bytes!("../../assets/zones/the-earth-forge.webp")),
    ("The Night Market",include_bytes!("../../assets/zones/the-night-market.webp")),
    ("The Reach",include_bytes!("../../assets/zones/the-reach.webp")),
    ("The Rift",include_bytes!("../../assets/zones/the-rift.webp")),
    ("Tideholm",include_bytes!("../../assets/zones/tideholm.webp")),
    ("Vvardenfell",include_bytes!("../../assets/zones/vvardenfell.webp")),
    ("West Weald",include_bytes!("../../assets/zones/west-weald.webp")),
    ("Western Skyrim",include_bytes!("../../assets/zones/skyrim.webp")),
    ("Wrothgar",include_bytes!("../../assets/zones/wrothgar.webp")),
];
#[test]
fn every_scene_is_distinct_and_decodes(){
    let mut seen=std::collections::HashSet::new();
    for (zone,data) in SCENES {
        assert!(seen.insert(data),"{zone}");
        let pic=::image::load_from_memory(data).unwrap();
        assert!(pic.width()>pic.height()*2,"{zone}");
    }
}
fn landscape(p:&Plan,app:&App)->image::Handle{
    if !p.photo.is_empty(){
        use std::hash::{Hash,Hasher};
        let mut hash=std::collections::hash_map::DefaultHasher::new();
        p.photo.hash(&mut hash);
        let spec=serde_json::json!({"kind":"local","bannerJpeg":p.photo,"stamp":hash.finish().to_string()});
        if let Some(h)=app.play.cache.images(&app.reference.data,&spec,0).sharp{return h}
    }
    let bytes=SCENES.iter().find(|(z,_)|z.eq_ignore_ascii_case(p.zone.trim())).unwrap_or(&SCENES[0]).1;
    thread_local!{static LAST:std::cell::RefCell<Option<(usize,image::Handle)>>=const{std::cell::RefCell::new(None)};}
    LAST.with(|slot|{
        let mut cache=slot.borrow_mut();
        let key=bytes.as_ptr() as usize;
        if let Some((k,h))=&*cache{if *k==key{return h.clone()}}
        let pixels=::image::load_from_memory(bytes).expect("Zone artwork").into_rgba8();
        let h=image::Handle::from_rgba(pixels.width(),pixels.height(),pixels.into_raw());
        *cache=Some((key,h.clone()));h
    })
}
fn strip(p:&Plan,app:&App,title:String,sub:String)->El<'static>{
    let art=image(landscape(p,app)).width(Fill).height(118).content_fit(iced::ContentFit::Cover);
    let content=container(column![text(title).font(crate::typography::HEADING).size(px(29)).color(INK),text(sub).color(GOLD)].spacing(8))
        .padding(18).center_y(Fill).style(|_|container::Style{background:Some(Color::from_rgba(0.02,0.04,0.02,0.78).into()),..Default::default()});
    iced::widget::stack![art,content].width(Fill).height(118).into()
}
fn banner(p:&Plan,app:&App)->El<'static>{
    let handle=landscape(p,app);
    let short=app.window_height<760. && px(16)<=18. && p.name.chars().count()<=24;
    let data=&app.reference.data;
    let count=p.steps.iter().filter(|s|s.done).count();
    let identity=session::party(data,p).into_iter().take(2)
        .chain(std::iter::once(p.zone.clone())).filter(|x|!x.is_empty()).collect::<Vec<_>>().join("   ·   ");
    let short=short && identity.chars().count()<=48;
    let content=column![
        text(p.name.clone()).size(px(if short{26}else{32})).font(crate::typography::HEADING).color(INK),
        text(identity).color(INK),
        text(format!("{count} of {} complete",p.steps.len())).color(INK),
        progress_bar(0.0..=p.steps.len().max(1) as f32,count as f32).height(11)
    ].spacing(if short{5}else{10}).max_width(490);
    let panel=container(content).padding(if short{12}else{24}).height(Fill).center_y(Fill).style(|_|container::Style{
        background:Some(Color::from_rgba(0.02,0.04,0.02,0.65).into()),..Default::default()
    });
    let art=image(handle.clone()).width(Fill).height(Fill).content_fit(iced::ContentFit::Cover);
    iced::widget::stack![container(art).height(if short{144}else{204}).width(Fill),panel].width(Fill).into()
}
fn pair(a:El<'static>,b:El<'static>,wide:bool)->El<'static>{
    if wide {row![container(a).width(iced::Length::FillPortion(3)),container(b).width(iced::Length::FillPortion(2))].spacing(16).into()}
    else {column![a,b].spacing(12).into()}
}
impl App {
    fn plan_editor(&self,p:&Plan)->El<'_>{
        if self.play.picking {return self.picker_panel(p)}
        let editing=self.play.editing_template.is_some();
        let active=self.reference.data["playSessions"]["active"].is_object();
        let mut buttons=row![].align_y(Alignment::Center).spacing(12);
        if !editing{buttons=buttons.push(action("Save as template",Save(true)))}
        buttons=buttons.push(horizontal_space()).push(action("Cancel",Cancel))
            .push(primary(if editing{"Save template"}else if active{"Save plan"}else{"Start session"},Save(false)));
        let data=&self.reference.data;
        let c=arr(data,"companions").iter().find(|c|c["id"]==p.companion).unwrap_or(&Value::Null);
        let builds=arr(data,"playerBuilds").iter().filter(|v|p.character.is_empty()||v["characterId"]==p.character).cloned().collect::<Vec<_>>();
        let scenes=SCENES.iter().map(|e|e.0).collect::<Vec<_>>();
        let selected=scenes.iter().copied().find(|z|z.eq_ignore_ascii_case(p.zone.trim()));
        let custom=self.play.custom_zone.unwrap_or(!p.zone.is_empty() && selected.is_none());
        let mut location=column![label("Zone")].width(Fill).spacing(6);
        if custom {
            location=location.push(field("Enter location","zone",&p.zone));
        }else{
            location=location.push(crate::keys::picker(scenes,Some(selected.unwrap_or(if p.zone.is_empty(){"Any zone"}else{"Choose a zone"})),|v:&'static str|
                send(Field("zone",if v=="Any zone"{String::new()}else{v.into()}))).width(Fill).padding(10));
        }
        let mut art=row![action(if custom{"Browse zones"}else{"Custom location"},CustomZone(!custom)),
            action(if p.photo.is_empty(){"Use screenshot"}else{"Replace screenshot"},Photo(false))].spacing(10);
        if !p.photo.is_empty(){art=art.push(action("Use zone artwork",Photo(true)))}
        let body=column![buttons,strip(p,self,if p.name.is_empty(){"Plan your session".into()}else{p.name.clone()},format!("{} activities   ·   {}",p.steps.len(),if p.zone.is_empty(){"Any zone"}else{&p.zone})),
            card(column![
                row![column![label("Session name"),field("Name this session","name",&p.name)].width(Fill).spacing(6),
                    location].spacing(14),
                row![pick("Character","character",&p.character,arr(data,"characters")),pick("Player build","player",&p.player,&builds)].spacing(14),
                row![pick("Companion","companion",&p.companion,arr(data,"companions")),pick("Companion build","build",&p.build,arr(c,"builds"))].spacing(14),
                art.wrap()
            ].spacing(12))].spacing(14);
        let mut list=column![row![widget_heading("Activities"),horizontal_space(),primary("+ Add activity",Picker(true))].align_y(Alignment::Center)].spacing(10);
        if p.steps.is_empty(){
            list=list.push(text("Choose activities from your lists or start with a test. You can reorder them before you start.").style(appearance::paint(MUTED)))
                .push(row![action("Companion test",Add("Companion test".into(),String::new(),String::new())),action("Player test",Add("Player test".into(),String::new(),String::new())),action("Custom activity",Add("Custom".into(),String::new(),String::new()))].spacing(10).wrap());
            return body.push(card(list)).into()
        }
        for (i,a) in p.steps.iter().enumerate(){
            let open=self.play.expanded==Some(i);
            let current=self.play.over.map_or(open,|j|j==i);
            let title=if a.title.trim().is_empty(){format!("New {}",a.kind.to_lowercase())}else{a.title.clone()};
            let kind=match a.kind.as_str(){"Custom"=>"Activity",other=>other};
            let summary=row![text(title).width(Fill).size(px(18)),
                text(kind.to_owned()).style(appearance::paint(GOLD)).size(px(14)),
                text(if open{"Done"}else{"Edit"}).style(appearance::paint(SAGE))].spacing(14).align_y(Alignment::Center);
            let grip=iced::widget::mouse_area(container(text(format!("≡  {}",i+1)).style(appearance::paint(GOLD))).padding(8))
                .interaction(iced::mouse::Interaction::Grab).on_press(send(Drag(i)));
            let line=row![grip,crate::keys::button(summary).width(Fill).padding(10)
                .style(move|theme,status|selection(theme,status,current)).on_press(send(Expand(i)))].spacing(6).align_y(Alignment::Center);
            list=list.push(iced::widget::horizontal_rule(1)).push(iced::widget::mouse_area(line).on_enter(send(Hover(i))));
            if !a.key.is_empty() && session::source(self,a).is_none(){list=list.push(row![text("Linked activity unavailable").width(Fill).style(appearance::paint(GOLD)),action("Replace link",ReplaceSource(i))].align_y(Alignment::Center))}
            if open {
                let mut detail=column![].spacing(9);
                if a.key.is_empty() && a.report.is_empty() && a.recorded.is_none(){
                    detail=detail.push(label(if a.kind.ends_with("test"){"Encounter name"}else{"Activity name"}))
                        .push(field("Enter a name","title",&a.title));
                }
                let instructions=self.play.instructions.get_or_init(||iced::widget::text_editor::Content::with_text(&a.instructions));
                detail=detail.push(label("Instructions")).push(iced::widget::text_editor(instructions)
                    .height(92).padding(10).wrapping(iced::advanced::text::Wrapping::WordOrGlyph)
                    .on_action(move|edit|send(InstructionEdit(i,edit))));
                let mut tools=row![].spacing(10).align_y(Alignment::Center);
                if i>0{tools=tools.push(action("Move up",Move(i,i-1)))}
                if i+1<p.steps.len(){tools=tools.push(action("Move down",Move(i,i+1)))}
                if !a.key.is_empty() && session::source(self,a).is_some(){tools=tools.push(action("Replace link",ReplaceSource(i)))}
                if a.recorded.is_none() && a.report.is_empty(){tools=tools.push(action("Remove from plan",Remove(i)))}
                list=list.push(container(detail.push(tools.wrap())).padding([6,14]).width(Fill));
            }
        }
        body.push(card(list)).into()
    }
    fn picker_panel(&self,p:&Plan)->El<'static>{
        let data=&self.reference.data;
        let st=&self.play;
        let replace=st.replacing.is_some();
        let mut toolbar=row![widget_heading(if replace{"Replace link"}else{"Add activities"}),horizontal_space(),action("Cancel",Picker(false))].spacing(12).align_y(Alignment::Center);
        if !st.chosen.is_empty(){toolbar=toolbar.push(primary(if replace{"Replace selected"}else{"Add selected"},Insert))}
        let mut sources=column![toolbar,
            text(if replace{"Choose one task. Its position and instructions will stay the same.".to_owned()}else{format!("{} selected   ·   Added in selection order",st.chosen.len())}).style(appearance::paint(SAGE)),
            field("Search tasks, goals, achievements and companions","search",&st.query)].spacing(12);
        if !replace && st.chosen.is_empty(){
            let mut add=row![label("Create")].align_y(Alignment::Center).spacing(10);
            for k in ["Custom","Companion test","Player test"]{add=add.push(action(k,Add(k.into(),String::new(),String::new())))}
            sources=sources.push(add.wrap());
        }
        let mut all=Vec::new();
        for t in &self.planner.tasks {all.push(("Checklist".to_owned(),"Checklist",t.title.clone(),t.title.clone()))}
        for t in arr(data,"items"){
            if !tasks::economy(t) && t["archived"]!=true && !s(t,"id").is_empty(){
                all.push((val(&t["type"]),"Task",val(&t["title"]),val(&t["id"])));
            }
        }
        if let Ok(board)=routines::board(data){
            for (i,slot) in board.iter().enumerate(){
                for a in &slot.activities {all.push((routines::ROSTER[i].1.to_owned(),"Companion daily",a.title.clone(),i.to_string()))}
            }
        }
        for t in arr(data,"achievements"){
            if !s(t,"id").is_empty(){all.push(("Achievements".into(),"Achievement",val(&t["title"]),val(&t["id"])))}
        }
        for item in &mut all{
            item.0=match item.0.as_str(){"daily"=>"Dailies","weekly"=>"Weeklies","goal"=>"Long-term goals",x=>x}.to_owned();
        }
        all.sort_by(|a,b|a.0.cmp(&b.0));
        let mut groups=vec!["All sources".to_owned()];
        for (g,..) in &all{if !groups.contains(g){groups.push(g.clone())}}
        let selected=if st.group.is_empty(){groups[0].clone()}else{st.group.clone()};
        sources=sources.push(crate::keys::picker(groups,Some(selected),|x|send(Group(x))).padding(9));
        let q=st.query.to_lowercase();
        let mut last=String::new();
        for (group,k,title,key) in all{
            if !st.group.is_empty() && st.group!="All sources" && st.group!=group{continue}
            if !format!("{group} {title}").to_lowercase().contains(&q)||p.steps.iter().any(|a|a.kind==k && a.key==key && (k!="Companion daily"||a.title==title)){continue}
            if last!=group{sources=sources.push(iced::widget::horizontal_rule(1)).push(text(group.clone()).style(appearance::paint(GOLD)));last=group}
            let item=(k.to_owned(),title.clone(),key);
            sources=sources.push(crate::keys::checkbox(title,st.chosen.contains(&item)).on_toggle(move|v|send(Mark(item.clone(),v))));
        }
        if last.is_empty(){sources=sources.push(text("No matching activities left to add."))}
        card(sources)
    }
    pub(super) fn session_view(&self)->El<'_>{

        if let Some(p)=&self.play.draft{return self.plan_editor(p)}
        let book=match session::read(&self.reference.data){Ok(b)=>b,Err(e)=>return text(e).into()};
        if let Some((_,saved)) = &self.play.deleting {
            return card(column![
                widget_heading("Delete this session?"),
                text(format!("{}   ·   {}",val(&saved["name"]),val(&saved["finished"]))).style(appearance::paint(GOLD)),
                text("Restore the recap, activity history and session notes from Settings → Recently Deleted for 30 days. Your journal reports, completed tasks, templates and current session will stay unchanged."),
                row![action("Keep session",KeepSession),delete_button("Delete session",DeleteSession)].spacing(16)
            ].spacing(16));
        }
        let recap=self.play.recap.is_some();
        let mut body=Column::new().spacing(16);
        if let Some(mut p)=self.play.recap.and_then(|i|book.history.get(i)).or(book.active.as_ref()).cloned(){
            if !recap {session::refresh(self,&mut p)}
            let mut tools=row![].spacing(10).align_y(Alignment::Center);
            if recap {
                tools=tools.push(action("Back to sessions",Open(true))).push(text(p.finished.chars().take(10).collect::<String>()));
                if !p.finished.is_empty() && !self.section_hidden(18){
                    let exists=self.reference.rows("adventures").iter().any(|e|e["session"]==p.finished);
                    tools=tools.push(card_action(if exists{"View journal entry"}else{"Save to Adventure Journal"},Msg::Adventure(crate::adventures::Action::FromSession(p.finished.clone()))));
                }
                if let Some(i)=self.play.recap { tools=tools.push(delete_button("Delete session",AskDelete(i))); }
            }else{
                tools=tools.push(action(if self.play.focus{"Show sidebar"}else{"Focus view"},Focus));
                if self.play.clock.running(){
                    tools=tools.push(action("Pause timer",Timing(Control::Pause))).push(action("Stop timer",Timing(Control::Stop)));
                }else if p.timer_stopped{
                    tools=tools.push(action("Continue timing",Timing(Control::Start)));
                }else if p.seconds>0 || p.elapsed>0{
                    tools=tools.push(action("Resume timer",Timing(Control::Start))).push(action("Stop timer",Timing(Control::Stop)));
                }else{tools=tools.push(action("Start session timer",Timing(Control::Start)))}
                if self.play.confirm {tools=tools.push(action("Cancel",Cancel)).push(primary("Confirm finish",Finish))}
                else {tools=tools.push(action("Finish session",Finish))}
            }
            let seconds=p.seconds.saturating_add(if recap || !self.play.clock.running(){p.elapsed}else{self.play.clock.seconds()});
            if !recap || seconds>0{tools=tools.push(text(format!("Session time   {}{}",session::time(seconds),if recap || self.play.clock.running(){""}else if p.timer_stopped{"   ·   Stopped"}else if seconds>0{"   ·   Paused"}else{""})).style(appearance::paint(SAGE)));}
            body=body.push(tools.wrap()).push(banner(&p,self));
            if !recap && self.play.fight.is_none(){
                if let Some(t)=p.checkpoint{
                    return body.push(card(column![widget_heading("Interrupted encounter"),
                        text(format!("Last recorded time   {}   ·   Offline time excluded",session::time(t))),
                        row![action("Discard time",Recover(false)),primary("Use recorded time",Recover(true))].spacing(14)].spacing(12))).into()
                }
            }
            let expanded=recap || self.play.plan_expanded;
            let mut heading=row![widget_heading(if recap{"Activity results"}else{"Session plan"})].align_y(Alignment::Center);
            if !recap {heading=heading.push(horizontal_space()).push(action("Minimize",ShowPlan(false)))}
            let mut list=column![heading].spacing(10);
            let selected=p.selected;
            for (i,a) in p.steps.iter().enumerate().filter(|_|expanded){
                if i>0{list=list.push(iced::widget::horizontal_rule(1))}
                let mut line=row![].align_y(Alignment::Center).spacing(10);
                if !recap && i==selected && !a.done && !a.skipped{
                    line=line.push(container(iced::widget::Space::new(4,44)).style(|_|container::Style{background:Some(GOLD.into()),..Default::default()}));
                }
                if recap || !a.report.is_empty(){line=line.push(text(if a.done {"Done"}else if a.skipped {"Skipped"}else{"Open"}).style(appearance::paint(if a.done{SAGE}else if a.skipped{GOLD}else{MUTED})))}
                else {line=line.push(crate::keys::checkbox("",a.done).on_toggle(move |_|send(Complete(i))))}
                let mut subtitle=if a.skipped && !recap{format!("↪  Skipped   ·   {}",a.kind)}else{a.kind.clone()};
                if recap && a.kind=="Companion test" && !p.party[2].is_empty(){
                    subtitle.push_str(&format!("   ·   {}",p.party[2]));
                }else if a.kind=="Companion test"{
                    if let Some(build)=self.reference.rows("companions").iter().find(|c|c["id"]==p.companion)
                        .and_then(|c|arr(c,"builds").iter().find(|b|b["id"]==p.build)){
                        subtitle.push_str(&format!("   ·   {}",val(&build["name"])))
                    }
                }
                let name:El<'static>=if a.done{
                    iced::widget::rich_text(vec![iced::widget::span(a.title.clone()).strikethrough(true).color(MUTED)]).size(px(18)).into()
                }else{text(a.title.clone()).size(px(18)).style(appearance::paint(INK)).into()};
                let title=column![name,text(subtitle).size(px(14)).style(appearance::paint(if a.skipped{GOLD}else{MUTED}))].spacing(4);
                if recap {line=line.push(title.width(Fill))}
                else {line=line.push(crate::keys::button(title).width(Fill).padding(9).on_press(send(Select(i))).style(move|theme,status|selection(theme,status,selected==i)))}
                if !recap && !a.report.is_empty(){line=line.push(action("View report",Report(i)))}
                list=list.push(line);
            }
            if !recap {list=list.push(action("+ Add from checklist",Picker(true)))}
            let mut next_header=row![widget_heading(if recap {"Session recap"}else{"Up next"})].align_y(Alignment::Center);
            if !expanded {
                let remaining=p.steps.iter().filter(|a|!a.done && !a.skipped).count();
                next_header=next_header.push(horizontal_space()).push(text(format!("{remaining} remaining")).style(appearance::paint(MUTED)))
                    .push(action("Show plan",ShowPlan(true))).spacing(12);
            }
            let mut detail=column![next_header.wrap()].spacing(14);
            if recap {
                let skipped=p.steps.iter().filter(|s|s.skipped && !s.done).count();
                let open=p.steps.iter().filter(|s|!s.done && !s.skipped).count();
                let completed=p.steps.iter().filter(|a|a.done).count();
                let mut counts=row![].spacing(10);
                for (name,num,color) in [("Completed",completed,SAGE),("Skipped",skipped,GOLD),("Unfinished",open,MUTED)]{
                    counts=counts.push(column![text(num.to_string()).font(crate::typography::HEADING).size(px(29)).style(appearance::paint(color)),text(name).size(px(14))].spacing(3).width(Fill))
                }
                detail=detail.push(counts);
                let tests=p.steps.iter().filter(|a|!a.report.is_empty()).count();
                let earned=p.steps.iter().filter(|a|a.kind=="Achievement" && a.done).count();
                if earned>0{
                    detail=detail.push(editor_heading(10,"Achievements",GOLD));
                    for a in p.steps.iter().filter(|a|a.kind=="Achievement" && a.done){detail=detail.push(text(a.title.clone()))}
                }
                if let Some([inc,out])=p.result.filter(|n|*n!=[0,0]){
                    detail=detail.push(iced::widget::horizontal_rule(1)).push(editor_heading(11,"Session earnings",GOLD));
                    for (name,v) in [("Income",inc),("Expenses",out),("Net profit",inc.saturating_sub(out))]{
                        detail=detail.push(row![text(name).width(Fill),text(crate::economy::gold(v as i128)).size(px(20)).font(crate::typography::HEADING).style(appearance::paint(if (name=="Expenses" && v>0) || v<0{iced::color!(0xef968d)}else{SAGE}))])
                    }
                }
                if open+skipped>0{
                    if let Some(i)=self.play.recap{detail=detail.push(action("Carry unfinished activities forward",Carry(i)))}
                }
                if tests>0{detail=detail.push(editor_heading(15,"Encounter highlights",GOLD))}
                for (i,a) in p.steps.iter().enumerate().filter(|(_,a)|!a.report.is_empty()){
                    detail=detail.push(iced::widget::horizontal_rule(1));
                    let tests=arr(&self.reference.data,journal::key(a.kind=="Companion test"));
                    if let Some(t)=tests.iter().find(|t|t["id"]==a.report){
                        detail=detail.push(text(a.title.clone()).style(appearance::paint(GOLD)));
                        for (k,name) in [("damageDuration","Encounter time"),("lowestHealth","Lowest health"),("deaths","Deaths"),("lostAggro","Aggro lost")]{
                            let v=journal::value(&t["measurements"][k]);
                            if !v.is_empty(){
                                let display=if k=="damageDuration"{journal::analysis::seconds(&v).map(|x|session::time(x as u64)).unwrap_or(v)}else if k=="lowestHealth"{format!("{v}%")}else{v};
                                detail=detail.push(row![text(name).width(Fill),text(display).size(px(22)).font(crate::typography::HEADING).style(appearance::paint(SAGE))].align_y(Alignment::Center))
                            }
                        }
                        detail=detail.push(action("View report",Report(i)));
                    }else{detail=detail.push(text(format!("{} · Report unavailable",a.title)).style(appearance::paint(MUTED)))}
                }
            }else if let Some(a)=p.steps.get(p.selected).filter(|a|!a.done && !a.skipped){
                detail=detail.push(editor_heading(match a.kind.as_str(){"Companion test"=>15,"Player test"=>8,"Achievement"=>10,"Checklist"=>1,"Companion daily"=>14,_=>2},a.title.clone(),GOLD));
                if !a.instructions.is_empty(){detail=detail.push(text(a.instructions.clone()))}
                if a.kind.ends_with(" test"){
                    if let Some(clock)=&self.play.fight{
                        detail=detail.push(text(format!("Encounter time   {}{}",session::time(clock.seconds()),if clock.running(){""}else{"   ·   Paused"})).size(px(25)).style(appearance::paint(SAGE)))
                            .push(row![if clock.running(){action("Pause",Encounter(Control::Pause))}else{action("Resume",Encounter(Control::Start))},
                                primary("Stop",Encounter(Control::Stop)),action("Open test",Test)].spacing(12).wrap());
                    }else if let Some(seconds)=a.recorded{
                        detail=detail.push(text(format!("Recorded   {}",session::time(seconds))).size(px(24)).style(appearance::paint(SAGE)))
                            .push(main_action("Record results",Test))
                            .push(action(if self.play.reset_pending {"Confirm reset"}else{"Reset time"},Encounter(Control::Reset)));
                    }else{
                        detail=detail.push(row![main_action("Start test",Test),action("Start timer",Encounter(Control::Start))].spacing(10).align_y(Alignment::Center));
                    }
                }else{
                    if a.kind=="Achievement"{
                        if let Some((i,t))=arr(&self.reference.data,"achievements").iter().enumerate().find(|(_,v)|v["id"]==a.key){
                            detail=detail.push(row![text(format!("{} / {}",crate::achievements::current(t),crate::achievements::target(t))).width(Fill),
                                card_action("+1 progress",Msg::Achievement(crate::achievements::Action::Adjust(i,1)))].align_y(Alignment::Center))
                        }
                    }
                    if a.kind=="Task"{
                        if let Some(t)=arr(&self.reference.data,"items").iter().find(|t|t["id"]==a.key && t["useNumeric"]==true && !tasks::economy(t)){
                            detail=detail.push(super::pocket_view::counter(&self.reference.data,t))
                        }
                    }
                    detail=detail.push(main_action("Mark complete",Complete(p.selected)))
                }
                if self.play.fight.is_none() && a.recorded.is_none(){detail=detail.push(action("Skip for now",Skip))}
            }else if let Some((i,a))=p.steps.iter().enumerate().find(|(_,a)|!a.done && !a.skipped){
                detail=detail.push(text(a.title.clone())).push(main_action("Continue with this activity",Select(i)));
            }else if let Some((i,a))=p.steps.iter().enumerate().find(|(_,a)|a.skipped && !a.done){
                detail=detail.push(text(format!("Skipped earlier   ·   {}",a.title)).style(appearance::paint(GOLD))).push(main_action("Revisit activity",Select(i)));
            }else{detail=detail.push(text("All activities complete.").style(appearance::paint(SAGE)));
                if !self.play.confirm{detail=detail.push(main_action("Finish session",Finish))}
            }
            body=body.push(if expanded {pair(card(list),card(detail),self.window_width>=1160.)}else{card(detail)});
            let notes_empty=p.notes.trim().is_empty();
            let notes:El<'_>=if recap{text(p.notes).into()}else{
                let notes=self.play.notes.get_or_init(||iced::widget::text_editor::Content::with_text(&p.notes));
                iced::widget::text_editor(notes).height(188).padding(12)
                    .wrapping(iced::advanced::text::Wrapping::WordOrGlyph)
                    .on_action(|edit|send(NoteEdit(edit))).into()
            };
            if !recap || !notes_empty{
                let mut heading=row![image(navigation::ledger(navigation::Ledger::Quill,GOLD)).width(26).height(26),widget_heading("Session notes")].spacing(10).align_y(Alignment::Center);
                if !recap && notes_empty{heading=heading.push(text("Jot down a thought…").style(appearance::paint(MUTED)))}
                body=body.push(card(column![heading,notes].spacing(10)))
            }
        }else{
            let intro=Plan::default();
            body=body.push(strip(&intro,self,"Where to next?".into(),"Start a blank plan or choose a routine below.".into()));
            body=body.push(row![editor_heading(2,"Session templates",GOLD),horizontal_space(),primary("+ Blank plan",New(usize::MAX))].align_y(Alignment::Center));
            let cols=if self.window_width>=1660. && px(16)<=18.{4}else if self.window_width>=1030.{2}else{1};
            let templates=session::starters().into_iter().chain(book.templates.iter().cloned()).enumerate().collect::<Vec<_>>();
            for group in templates.chunks(cols){
                let mut line=iced::widget::Row::new().spacing(14);
                for (i,p) in group{
                    let (page,sub)=match *i{
                        0=>(15,"Time encounters and compare builds."),
                        1=>(2,"Work through recurring tasks together."),
                        2=>(4,"Discover a zone at your own pace."),
                        3=>(11,"Track a route from gathering to sales."),
                        _=>(12,"Your saved routine")
                    };
                    let mut controls=row![action("Use template",New(*i))].spacing(8);
                    if *i>=4{controls=controls.push(action("Edit",Template(*i-4))).push(action("Duplicate",Duplicate(*i-4)))}
                    let tile=column![row![image(navigation::icon(page,GOLD)).width(32).height(32),horizontal_space(),
                        text(format!("{} activities",p.steps.len())).style(appearance::paint(SAGE))].align_y(Alignment::Center),
                        text(p.name.clone()).font(crate::typography::HEADING).size(px(23)),
                        text(sub).size(px(15)).style(appearance::paint(MUTED)),controls.wrap()].spacing(12);
                    line=line.push(container(card(tile)).width(Fill));
                }
                for _ in group.len()..cols{line=line.push(horizontal_space())}
                body=body.push(line)
            }
        }
        if !recap && !book.history.is_empty() && !self.play.focus{
            body=body.push(self.history_panel(&book));
        }
        body.into()
    }
    fn history_panel(&self,book:&session::Book)->El<'static>{
        let d=&self.reference.data;
        let index=book.history.iter().map(|p|{
            let [character,companion,build,player]=session::party(d,p);
            let date=p.finished.get(..10).unwrap_or("").to_owned();
            let kinds=p.steps.iter().map(|a|a.kind.clone()).collect::<Vec<_>>();
            [vec![date],vec![character],vec![companion],vec![p.zone.clone()],vec![build,player],kinds]
        }).collect::<Vec<_>>();
        let mut filters=iced::widget::Row::new().spacing(8);
        for (i,name) in ["Any date","Character","Companion","Zone","Build","Activity"].into_iter().enumerate(){
            let values=index.iter().flat_map(|r|r[i].iter()).filter(|x|!x.is_empty()).cloned().collect::<std::collections::BTreeSet<_>>();
            if values.is_empty(){continue}
            let choices=std::iter::once(name.to_owned()).chain(values).collect::<Vec<_>>();
            let f=&self.play.filters[i];
            let selected=if f.is_empty(){name.into()}else{f.clone()};
            filters=filters.push(crate::keys::picker(choices,Some(selected),move|v:String|send(Filter(i,if v==name{String::new()}else{v}))).padding(8).width(165));
        }
        let mut panel=column![row![editor_heading(12,"Session history",GOLD),horizontal_space(),action("Clear filters",Clear)].align_y(Alignment::Center),
            field("Search sessions, companions, builds, notes or activities","search",&self.play.query),filters.wrap()].spacing(12);
        let mut shown=0;
        let q=self.play.query.trim().to_lowercase();
        for (i,p) in book.history.iter().enumerate(){
            let tags=&index[i];
            if self.play.filters.iter().enumerate().any(|(n,v)|!v.is_empty()&&!tags[n].contains(v)){continue}
            if !format!("{} {} {}",p.name,p.notes,tags.concat().join(" ")).to_lowercase().contains(&q) &&
                !p.steps.iter().any(|a|a.title.to_lowercase().contains(&q)){continue}
            let completed=p.steps.iter().filter(|a|a.done).count();
            let meta=tags[..5].concat().into_iter().filter(|v|!v.is_empty()).collect::<Vec<_>>().join("   ·   ");
            let title=column![text(p.name.clone()).font(crate::typography::HEADING).size(px(22)),
                text(meta).size(px(14)).style(appearance::paint(MUTED)),
                text(format!("{completed} of {} complete   ·   {}",p.steps.len(),if p.seconds==0{"Untimed".into()}else{session::time(p.seconds)})).style(appearance::paint(SAGE))].spacing(6).width(Fill);
            let mut line=row![image(navigation::icon(12,GOLD)).width(36).height(36),title,action("View recap",Recap(i))].align_y(Alignment::Center).spacing(14);
            if self.window_width>=1120.{line=line.push(action("Delete…",AskDelete(i)))}
            panel=panel.push(iced::widget::horizontal_rule(1)).push(line);shown+=1;
        }
        if shown==0{panel=panel.push(text("No sessions match. Clear filters to see all sessions."))}
        card(panel)
    }
}
