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
fn field(name:&'static str,k:&'static str,v:&str)->El<'static>{
    text_input(name,v).padding(10).on_input(move|x|send(Field(k,x))).into()
}
fn pick(name:&'static str,k:&'static str,id:&str,rows:&[Value])->El<'static>{
    let mut choices=vec![("".to_owned(),"None".to_owned())];
    choices.extend(rows.iter().map(|r|(val(&r["id"]),val(&r["name"]))));
    let names=choices.iter().enumerate().map(|(i,(_,x))|if i==0{x.clone()}else{format!("{i}. {x}")}).collect::<Vec<_>>();
    let current=choices.iter().position(|c|c.0==id).map(|i|names[i].clone());
    let opts=names.clone();
    column![label(name),crate::keys::picker(opts,current,move |x|{
        let i=names.iter().position(|n|n==&x).unwrap_or(0);
        send(Field(k,choices[i].0.clone()))
    }).placeholder("Select").width(Fill).padding(9)].spacing(6).width(Fill).into()
}
fn banner(p:&Plan,data:&Value)->El<'static>{
    static ART:std::sync::OnceLock<image::Handle>=std::sync::OnceLock::new();
    let handle=ART.get_or_init(||{
        let pixels=::image::load_from_memory(include_bytes!("../../assets/blackwood.webp")).expect("Blackwood artwork").into_rgba8();
        image::Handle::from_rgba(pixels.width(),pixels.height(),pixels.into_raw())
    });
    let count=p.steps.iter().filter(|s|s.done).count();
    let identity=[("characters",&p.character),("companions",&p.companion)].into_iter()
        .filter_map(|(k,id)|arr(data,k).iter().find(|r|r["id"]==id.as_str()).map(|r|val(&r["name"])))
        .chain(std::iter::once(p.zone.clone())).filter(|x|!x.is_empty()).collect::<Vec<_>>().join("   ·   ");
    let content=column![
        text(p.name.clone()).size(px(32)).font(crate::typography::HEADING).color(INK),
        text(identity).color(INK),
        text(format!("{count} of {} complete",p.steps.len())).color(INK),
        progress_bar(0.0..=p.steps.len().max(1) as f32,count as f32).height(11)
    ].spacing(10).max_width(490);
    let panel=container(content).padding(24).height(Fill).center_y(Fill).style(|_|container::Style{
        background:Some(Color::from_rgba(0.02,0.04,0.02,0.65).into()),..Default::default()
    });
    let art=image(handle.clone()).width(Fill).height(Fill).content_fit(iced::ContentFit::Cover);
    iced::widget::stack![container(art).height(204).width(Fill),panel].width(Fill).into()
}
fn pair(a:El<'static>,b:El<'static>,wide:bool)->El<'static>{
    if wide {row![container(a).width(iced::Length::FillPortion(3)),container(b).width(iced::Length::FillPortion(2))].spacing(16).into()}
    else {column![a,b].spacing(12).into()}
}
impl App {
    fn plan_editor(&self,p:&Plan)->El<'static>{
        let mut buttons=row![action("Cancel",Cancel)].spacing(12);
        if self.play.editing_template.is_none(){buttons=buttons.push(action("Save as template",Save(true)))}
        buttons=buttons.push(primary("Save plan",Save(false)));
        let data=&self.reference.data;
        let c=arr(data,"companions").iter().find(|c|c["id"]==p.companion).unwrap_or(&Value::Null);
        let builds=arr(data,"playerBuilds").iter().filter(|v|p.character.is_empty()||v["characterId"]==p.character).cloned().collect::<Vec<_>>();
        let mut body=column![buttons.wrap(),card(column![
            label("Session name"),field("Name this session","name",&p.name),
            row![pick("Character","character",&p.character,arr(data,"characters")),pick("Player build","player",&p.player,&builds)].spacing(12),
            row![pick("Companion","companion",&p.companion,arr(data,"companions")),pick("Companion build","build",&p.build,arr(c,"builds"))].spacing(12),
            label("Zone"),field("Zone","zone",&p.zone)
        ].spacing(10))].spacing(16);
        let mut list=column![widget_heading("Session plan")].spacing(10);
        for (i,a) in p.steps.iter().enumerate(){
            let current=p.selected==i;
            let mut line=row![crate::keys::button(text(if a.title.is_empty(){a.kind.clone()}else{a.title.clone()}))
                .width(Fill).padding(8).style(move|theme,status|selection(theme,status,current)).on_press(send(Select(i)))].align_y(Alignment::Center).spacing(6);
            if i>0 {line=line.push(action("Up",Move(i,i-1)))}
            if i+1<p.steps.len(){line=line.push(action("Down",Move(i,i+1)))}
            list=list.push(line.push(action("Remove",Remove(i))));
        }
        let mut detail=column![widget_heading("Activity details")].spacing(10);
        if let Some(a)=p.steps.get(p.selected){
            detail=detail.push(text(a.kind.clone()).style(appearance::paint(GOLD)));
            if a.key.is_empty() && a.report.is_empty(){detail=detail.push(field("Activity or encounter","title",&a.title))}
            else {detail=detail.push(text(a.title.clone()))}
            detail=detail.push(label("Instructions")).push(field("Things to remember","instructions",&a.instructions));
        }else{detail=detail.push(text("Add an activity below to get started."))}
        body=body.push(pair(card(list),card(detail),self.window_width>=1150.));
        let mut add=row![].spacing(10);
        for k in ["Custom","Companion test","Player test"] {
            add=add.push(action(k,Add(k.into(),String::new(),String::new())))
        }
        let mut sources=column![widget_heading("Add activity"),add.wrap(),field("Search tasks and companion dailies","search",&self.play.query)].spacing(10);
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
        let q=self.play.query.to_lowercase();
        for (group,k,title,key) in all{
            let name=format!("{group}   ·   {title}");
            if name.to_lowercase().contains(&q) && !p.steps.iter().any(|a|a.kind==k && a.key==key && a.title==title){
                sources=sources.push(row![text(name).width(Fill),action("Add",Add(k.into(),title,key))].align_y(Alignment::Center))
            }
        }
        body.push(card(sources)).into()
    }
    pub(super) fn session_view(&self)->El<'static>{

        if let Some(p)=&self.play.draft{return self.plan_editor(p)}
        let book=match session::read(&self.reference.data){Ok(b)=>b,Err(e)=>return text(e).into()};
        if let Some((_,saved)) = &self.play.deleting {
            return card(column![
                widget_heading("Delete this session?"),
                text(format!("{}   ·   {}",val(&saved["name"]),val(&saved["finished"]))).style(appearance::paint(GOLD)),
                text("This permanently removes the saved recap, activity history and session notes. Your journal reports, completed tasks, templates and current session will stay unchanged."),
                row![action("Keep session",KeepSession),delete_button("Delete permanently",DeleteSession)].spacing(16)
            ].spacing(16));
        }
        let recap=self.play.recap.is_some();
        let mut body=Column::new().spacing(16);
        if let Some(mut p)=self.play.recap.and_then(|i|book.history.get(i)).or(book.active.as_ref()).cloned(){
            if !recap {session::refresh(self,&mut p)}
            let mut tools=row![].spacing(10).align_y(Alignment::Center);
            if recap {
                tools=tools.push(action("Back to sessions",Open(true))).push(text(p.finished.clone()));
                if let Some(i)=self.play.recap { tools=tools.push(delete_button("Delete session",AskDelete(i))); }
            }else{
                tools=tools.push(action("Edit plan",Edit));
                tools=tools.push(if self.play.clock.running(){action("Pause session",Timing(Control::Pause))}else{action(if p.seconds==0 {"Start clock"}else{"Resume clock"},Timing(Control::Start))});
                if self.play.confirm {tools=tools.push(action("Cancel",Cancel)).push(primary("Confirm finish",Finish))}
                else {tools=tools.push(action("Finish session",Finish))}
            }
            let seconds=p.seconds+if recap{0}else{self.play.clock.seconds()};
            tools=tools.push(text(format!("Session time   {}",session::time(seconds))).style(appearance::paint(SAGE)));
            body=body.push(tools.wrap()).push(banner(&p,&self.reference.data));
            let expanded=recap || self.play.plan_expanded;
            let mut heading=row![widget_heading("Session plan")].align_y(Alignment::Center);
            if !recap {heading=heading.push(horizontal_space()).push(action("Minimize",ShowPlan(false)))}
            let mut list=column![heading].spacing(10);
            let selected=p.selected;
            for (i,a) in p.steps.iter().enumerate().filter(|_|expanded){
                let mut line=row![].align_y(Alignment::Center).spacing(10);
                if recap || !a.report.is_empty(){line=line.push(text(if a.done {"Done"}else if a.skipped {"Skipped"}else{"Open"}).style(appearance::paint(SAGE)))}
                else {line=line.push(crate::keys::checkbox("",a.done).on_toggle(move |_|send(Complete(i))))}
                let mut subtitle=if a.skipped{format!("Skipped   ·   {}",a.kind)}else{a.kind.clone()};
                if a.kind=="Companion test"{
                    if let Some(build)=self.reference.rows("companions").iter().find(|c|c["id"]==p.companion)
                        .and_then(|c|arr(c,"builds").iter().find(|b|b["id"]==p.build)){
                        subtitle.push_str(&format!("   ·   {}",val(&build["name"])))
                    }
                }
                let title=column![text(a.title.clone()).size(px(18)).style(appearance::paint(if a.done {MUTED}else{INK})),text(subtitle).size(px(14)).style(appearance::paint(MUTED))].spacing(4);
                if recap {line=line.push(title.width(Fill))}
                else {line=line.push(crate::keys::button(title).width(Fill).padding(9).on_press(send(Select(i))).style(move|theme,status|selection(theme,status,selected==i)))}
                if !recap && !a.report.is_empty(){line=line.push(action("View report",Report(i)))}
                list=list.push(line);
            }
            if !recap {list=list.push(action("+ Add from checklist",Edit))}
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
                detail=detail.push(text(format!("{skipped} skipped   ·   {open} unfinished")));
                for (i,a) in p.steps.iter().enumerate().filter(|(_,a)|!a.report.is_empty()){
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
                    }
                }
            }else if let Some(a)=p.steps.get(p.selected).filter(|a|!a.done && !a.skipped){
                detail=detail.push(editor_heading(if a.kind=="Companion test"{15}else{8},a.title.clone(),GOLD)).push(text(a.instructions.clone()))
                    ;
                if a.kind.ends_with(" test"){
                    if let Some(clock)=&self.play.fight{
                        detail=detail.push(text(format!("Encounter   {}",session::time(clock.seconds()))).size(px(25)).style(appearance::paint(SAGE)))
                            .push(row![if clock.running(){action("Pause",Encounter(Control::Pause))}else{action("Resume",Encounter(Control::Start))},
                                primary("Stop",Encounter(Control::Stop))].spacing(12));
                    }else if let Some(seconds)=a.recorded{
                        detail=detail.push(text(format!("Recorded   {}",session::time(seconds))).size(px(24)).style(appearance::paint(SAGE)))
                            .push(primary("Record results",Test))
                            .push(action(if self.play.reset_pending {"Confirm reset"}else{"Reset time"},Encounter(Control::Reset)));
                    }else{
                        detail=detail.push(row![primary("Start test",Test),action("Start timer",Encounter(Control::Start))].spacing(10).wrap());
                    }
                }else{detail=detail.push(primary("Mark complete",Complete(p.selected)))}
                if self.play.fight.is_none() && a.recorded.is_none(){detail=detail.push(action("Skip for now",Skip))}
            }else {detail=detail.push(text("Select another activity or finish your session."))}
            body=body.push(if expanded {pair(card(list),card(detail),self.window_width>=1160.)}else{card(detail)});
            let notes:El<'static>=if recap{text(p.notes).into()}else{field("Jot down a thought…","notes",&p.notes)};
            body=body.push(card(column![widget_heading("Session notes"),notes].spacing(10)));
        }else{
            let mut tiles=column![row![widget_heading("Session templates"),horizontal_space(),primary("Blank plan",New(usize::MAX))]].spacing(12);
            for (i,p) in session::starters().into_iter().chain(book.templates.iter().cloned()).enumerate(){
                let mut line=row![text(p.name).size(px(19)).width(Fill),text(format!("{} activities",p.steps.len())),action("Use template",New(i))].spacing(12).align_y(Alignment::Center);
                if i>=4{line=line.push(action("Edit",Template(i-4)))}
                tiles=tiles.push(line.wrap())
            }
            body=body.push(card(tiles));
        }
        if !recap && !book.history.is_empty(){
            let mut history=column![widget_heading("Session history"),field("Search sessions and activities","search",&self.play.query)].spacing(12);
            for (i,p) in book.history.iter().enumerate(){
                let q=self.play.query.to_lowercase();
                if format!("{} {} {}",p.name,p.zone,p.finished).to_lowercase().contains(&q)||p.steps.iter().any(|a|a.title.to_lowercase().contains(&q)){
                    history=history.push(row![text(format!("{}   ·   {}",p.finished.get(..10).unwrap_or(""),p.name)).width(Fill),action("View recap",Recap(i)),delete_button("Delete session",AskDelete(i))].spacing(12).align_y(Alignment::Center).wrap());
                }
            }
            body=body.push(card(history));
        }
        body.into()
    }
}
