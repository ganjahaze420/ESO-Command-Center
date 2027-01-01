use super::*;
use crate::{pocket::{self,Action::*,Layout,PRESETS,WIDGETS},session::{Action as Act,Control},typography::label as text};
use iced::widget::{column,progress_bar,mouse_area,slider};
use Msg::{Pocket,Session};

fn hint(msg:&'static str)->El<'static>{
    text(msg).size(14).style(appearance::paint(MUTED)).into()
}
pub(super) fn filters(n:usize,done:bool,open:usize,completed:usize)->El<'static>{
    let tab=move|title:&str,on:bool,count:usize|{
        crate::keys::button(text(format!("{title}  {count}")).size(14))
            .width(Fill).padding([5,7]).style(if done==on{button::primary}else{button::secondary})
            .on_press(Pocket(ShowCompleted(n,on)))
    };
    row![tab("Open",false,open),tab("Completed",true,completed)].spacing(6).into()
}
pub(super) fn counter(d:&serde_json::Value,t:&serde_json::Value)->El<'static>{
    let id=s(t,"id").to_owned();
    let current=tasks::amount(d,t).unwrap_or_default();
    let delta=tasks::increment(t);
    let adjust=move|sign:i64|{
        let label=if sign<0{format!("−{delta}")}else{format!("+{delta}")};
        crate::keys::button(text(label).size(15)).padding([5,10]).style(button::secondary)
            .on_press_maybe((sign>0 || current>0).then(||Msg::Tracker(tasks::Action::Adjust(id.clone(),sign))))
    };
    row![adjust(-1),text(format!("{current} / {}",tasks::total(t))).size(15),adjust(1)]
        .spacing(10).align_y(Alignment::Center).wrap().into()
}
fn grip_bar()->El<'static>{
    container(iced::widget::Space::new(15,2)).style(|_|container::Style{background:Some(GOLD.into()),..Default::default()}).into()
}
fn compact_button(name:&'static str,action:pocket::Action)->El<'static>{
    crate::keys::button(text(name).size(15)).padding([5,8]).style(button::secondary).on_press(Pocket(action)).into()
}
impl App {
    fn compact_allowed(&self,n:usize)->bool{
        match n{0|10|11|12=>true,_=>!self.section_hidden(WIDGETS[n].1)}
    }
    fn compact_editor(&self,l:&Layout)->El<'static>{
        let st=&self.pocket;
        let mut list=column![
            row![widget_heading(PRESETS[pocket::selected(&self.reference.data)]).width(Fill),compact_button("Reset",Defaults)].align_y(Alignment::Center),
            crate::keys::checkbox("Glass panels",l.glass).on_toggle(|v|Pocket(Glass(v)))
        ].spacing(10);
        if l.glass{
            list=list.push(row![text(format!("Opacity  {}%",l.opacity)).size(15),
                slider(40..=96,l.opacity,|v|Pocket(Opacity(v)))].align_y(Alignment::Center).spacing(10))
        }
        list=list.push(hint("Drag or use the arrows to reorder. Uncheck to hide. Scroll down to add widgets."));
        for (i,&n) in l.shown.iter().enumerate(){
            let grip=mouse_area(container(column![grip_bar(),grip_bar(),grip_bar()].spacing(4)).padding(5))
                .interaction(iced::mouse::Interaction::Grab).on_press(Pocket(Drag(n)));
            let mut line=row![grip,crate::keys::checkbox(WIDGETS[n].0,true).on_toggle(move |_|Pocket(Toggle(n))).width(Fill)].spacing(5).align_y(Alignment::Center);
            if i>0{line=line.push(compact_button("↑",Shift(n,l.shown[i-1])))}
            if i+1<l.shown.len(){line=line.push(compact_button("↓",Shift(n,l.shown[i+1])))}
            let active=st.over==Some(n) || st.dragging==Some(n);
            list=list.push(mouse_area(container(line).padding(4).width(Fill)
                .style(move|theme|surface(theme,PANEL,if active{GOLD}else{EDGE}))).on_enter(Pocket(Hover(n))));
        }
        let mut more=false;
        for (n,(name,_)) in WIDGETS.iter().enumerate(){
            if !l.shown.contains(&n) && self.compact_allowed(n){
                if !more{list=list.push(label("Available widgets"));more=true}
                list=list.push(crate::keys::checkbox(*name,false).on_toggle(move |_|Pocket(Toggle(n))));
            }
        }
        list.into()
    }
    fn compact_watch(&self)->El<'static>{
        let clock=&self.pocket.watch;
        let mut tools=row![text(session::time(clock.seconds())).size(22).style(appearance::paint(SAGE))].spacing(7).align_y(Alignment::Center);
        if clock.running(){
            tools=tools.push(compact_button("Pause",Watch(Control::Pause))).push(compact_button("Stop",Watch(Control::Stop)));
        }else{
            if !clock.stopped{tools=tools.push(compact_button(if clock.paused(){"Resume"}else{"Start"},Watch(Control::Start)))}
            if clock.paused(){tools=tools.push(compact_button("Stop",Watch(Control::Stop)))}
            if clock.stopped || clock.paused(){tools=tools.push(compact_button("Reset",Watch(Control::Reset)))}
        }
        tools.wrap().into()
    }
    fn compact_session(&self)->El<'_>{
        let d=&self.reference.data;
        let st=&self.pocket;
        let mut body=Column::new().spacing(8);
        if let Some(mut p)=session::read(d).ok().and_then(|b|b.active){
            session::refresh(self,&mut p);
            let count=p.steps.iter().filter(|a|a.done).count();
            let current=p.steps.get(p.selected).filter(|a|!a.done && !a.skipped);
            if !st.folded{
                body=body.push(row![text(p.name.clone()).width(Fill).style(appearance::paint(GOLD)),text(format!("{count} / {}",p.steps.len()))].spacing(10))
                    .push(progress_bar(0.0..=p.steps.len().max(1) as f32,count as f32).height(7));
                if let Some(c)=crate::companions::rows(d,"companions").iter().find(|c|c["id"]==p.companion){
                    let builds=crate::companions::rows(c,"builds");
                    let build=builds.iter().find(|b|b["id"]==p.build).or_else(||builds.iter().find(|b|b["id"]==c["activeBuildId"]));
                    body=body.push(text(format!("{}   ·   {}",s(c,"name"),build.map_or("No build",|b|s(b,"name")))).size(15));
                }
            }
            if p.checkpoint.is_some() && self.play.fight.is_none(){
                body=body.push(card_action("Recover interrupted timer",Pocket(Plan)));
            }else if let Some(a)=current{
                body=body.push(text(a.title.clone()).size(20).style(appearance::paint(SAGE)));
                let mut controls=iced::widget::Row::new().spacing(8).align_y(Alignment::Center);
                if let Some(clock)=&self.play.fight{
                    controls=controls.push(text(session::time(clock.seconds())).size(21))
                        .push(if clock.running(){card_action("Pause",Session(Act::Encounter(Control::Pause)))}else{card_action("Resume",Session(Act::Encounter(Control::Start)))})
                        .push(card_action("Stop",Session(Act::Encounter(Control::Stop))));
                    if !st.folded{controls=controls.push(card_action("Open test",Pocket(Record)))}
                }else if let Some(seconds)=a.recorded{
                    controls=controls.push(text(session::time(seconds))).push(card_action("Record results",Pocket(Record)));
                }else{
                    if a.kind.ends_with(" test"){
                        controls=controls.push(card_action("Start timer",Session(Act::Encounter(Control::Start))))
                            .push(card_action("Test",Pocket(Record)));
                    }else{
                        if a.kind=="Task"{
                            if let Some(t)=self.reference.rows("items").iter().find(|t|t["id"]==a.key && t["useNumeric"]==true && !tasks::economy(t)){
                                body=body.push(counter(d,t));
                            }
                        }
                        controls=controls.push(card_action("Complete",Session(Act::Complete(p.selected))));
                    }
                    controls=controls.push(card_action("Skip",Session(Act::Skip)));
                }
                body=body.push(controls.wrap());
                if !st.folded{
                    let mut next=p.clone();
                    next.advance();
                    if next.selected!=p.selected{body=body.push(text(format!("Next   ·   {}",next.steps[next.selected].title)).size(15).style(appearance::paint(MUTED)))}
                }
            }else if let Some((i,a))=p.steps.iter().enumerate().find(|(_,a)|a.skipped && !a.done){
                body=body.push(hint("Skipped earlier")).push(text(a.title.clone()).size(18))
                    .push(row![card_action("Revisit",Session(Act::Select(i))),card_action("Review session",Pocket(Plan))].spacing(8).wrap());
            }else{body=body.push(card_action("Review session",Pocket(Plan)))}
            if !st.folded {
                let notes=self.play.notes.get_or_init(||iced::widget::text_editor::Content::with_text(&p.notes));
                body=body.push(label("Session notes")).push(iced::widget::text_editor(notes).height(104).padding(9)
                    .wrapping(iced::advanced::text::Wrapping::WordOrGlyph)
                    .on_action(|edit|Session(Act::NoteEdit(edit))));
            }
        }else{body=body.push(card_action("Start a session",Pocket(Plan)))}
        body.into()
    }
    fn compact_widget(&self,n:usize)->El<'_>{
        let d=&self.reference.data;
        let mut body=Column::new().spacing(9);
        let done=self.pocket.completed[n];
        let mut counts=[0usize;2];
        let mut include=|complete:bool|{
            counts[complete as usize]+=1;
            complete==done
        };
        let mut empty="No activities yet.";
        match n{
            0=>return self.compact_session(),
            1|3|4=>{
                for t in self.records(WIDGETS[n].1).into_iter().filter(|v|v["pinned"]==true && v["archived"]!=true && tasks::matches_character(v,&self.tasks.who)){
                    let id=s(t,"id").to_owned();
                    if id.is_empty() || !include(tasks::completed(d,t)){continue}
                    body=body.push(crate::keys::checkbox(s(t,"title").to_owned(),tasks::completed(d,t)).width(Fill)
                        .on_toggle(move |_|Msg::Tracker(tasks::Action::Done(id.clone()))));
                    if t["useNumeric"]==true && !tasks::economy(t) && !tasks::completed(d,t){
                        body=body.push(counter(d,t));
                    }
                    if n==4 || t["useNumeric"]==true{
                        body=body.push(meter(tasks::percent(d,t),SAGE));
                    }
                }
                empty="Pin tasks in Full view to show them here.";
            }
            2=>{
                let board=match routines::board(d){Ok(b)=>b,Err(e)=>return text(e).into()};
                for (i,c) in board.iter().enumerate(){
                    if !routines::included(d,i) || c.pins.is_empty(){continue}
                    let mut first=true;
                    for &j in &c.pins{
                        let Some(a)=c.activities.get(j) else{continue};
                        if !include(a.done){continue}
                        if first{
                            body=body.push(text(routines::ROSTER[i].1).style(appearance::paint(GOLD)));
                            first=false;
                        }
                        body=body.push(crate::keys::checkbox(a.title.clone(),a.done).width(Fill)
                            .on_toggle(move|v|Msg::Routine(routines::Action::Edit(i,routines::Edit::Done(j,v)))));
                    }
                }
                empty="Pin activities in Companion Dailies to see them here.";
            }
            5=>{
                if self.path.is_none(){return hint("Check the local planner file before restarting.")}
                for (i,t) in self.planner.tasks.iter().enumerate(){
                    if !include(t.done){continue}
                    let line=row![crate::keys::checkbox(t.title.clone(),t.done).on_toggle(move|v|Msg::Check(i,v)).width(Fill),
                        card_action("Edit",Msg::RenameTask(i))].align_y(Alignment::Center).spacing(8);
                    body=body.push(iced::widget::horizontal_rule(1)).push(self.personal_details(i,t,line.into()));
                }
                empty="Your checklist is empty.";
            }
            6=>{
                let b=economy::balances(d);
                body=body.push(economy_view::pocket_balances(b));
                if let Some([inc,out])=session::read(d).ok().and_then(|b|b.active).and_then(|p|p.opening){
                    let net=b.net()-i128::from(inc)+i128::from(out);
                    body=body.push(row![text("Session net").width(Fill),text(economy::gold(net)).style(appearance::paint(if net<0{iced::color!(0xed948d)}else{SAGE}))]);
                }
                if !self.pocket.folded{
                    body=body.push(economy_view::compact_actions(economy::opening(d).0.is_some()));
                }
            }
            7=>{
                for t in self.reference.rows("items").iter().filter(|v|tasks::economy(v) && v["archived"]!=true && tasks::matches_character(v,&self.tasks.who)){
                    if !include(tasks::completed(d,t)){continue}
                    body=body.push(text(s(t,"title").to_owned())).push(meter(tasks::percent(d,t),GOLD))
                        .push(text(format!("{} / {}",economy::display(tasks::amount(d,t).map(i128::from)),economy::gold(tasks::total(t).into()))).size(14));
                }
                empty="Create a gold goal in Economy to track it here.";
            }
            8=>return self.pocket_research().unwrap_or_else(||hint("No active research.")),
            9=>{
                let active=&d["playSessions"]["active"];
                let id=s(active,"companion");
                let who=if id.is_empty(){&self.companions.featured}else{id};
                let Some(c)=adventurer::featured(d,true,who) else{return hint("Choose a companion in Full view.")};
                let build=companions::rows(c,"builds").iter().find(|b|!s(active,"build").is_empty() && b["id"]==active["build"])
                    .unwrap_or_else(||companions::active(c));
                let portrait=companion_view::face(c,self.companions.photos.get(s(c,"id")),56.);
                body=body.push(row![portrait,column![text(s(c,"name").to_owned()).size(19).font(crate::typography::HEADING),
                    text(s(build,"name").to_owned()).style(appearance::paint(SAGE)),
                    text(format!("Rapport   ·   {}",adventurer::stat(c,"rapport"))).size(14)].width(Fill).spacing(3)].spacing(12).align_y(Alignment::Center));
                if let Some(bar)=adventurer::rapport_meter(c){body=body.push(bar)}
            }
            10=>return self.compact_watch(),
            11=>{
                let notes=self.pocket.quick.get_or_init(||iced::widget::text_editor::Content::with_text(s(&d["settings"],"compactNotes")));
                body=body.push(iced::widget::text_editor(notes).height(115).padding(9)
                    .wrapping(iced::advanced::text::Wrapping::WordOrGlyph).on_action(|edit|Pocket(Quick(edit))));
            }
            12=>{
                if let Ok(times)=cycles::countdowns(&d["settings"],chrono::Utc::now()){
                    for (name,time) in [("Daily",times[0]),("Weekly",times[1])]{
                        let time=time.max(0);
                        body=body.push(row![text(name).width(Fill),text(format!("{}h {:02}m {:02}s",time/3600,time/60%60,time%60)).style(appearance::paint(SAGE))])
                    }
                }else{return hint("Check your reset settings.")}
            }
            _=>{}
        }
        if matches!(n,1..=5|7){
            let mut list=column![filters(n,done,counts[0],counts[1])].spacing(9);
            if n==5{
                let quick=text_input("Add a task…",&self.draft).padding(8).on_input(Msg::Draft).on_submit(Msg::Add);
                list=list.push(row![quick,crate::keys::button(text("Add")).padding([7,10])
                    .on_press_maybe((!self.draft.trim().is_empty()).then_some(Msg::Add))].spacing(8).align_y(Alignment::Center))
            }
            if counts[done as usize]==0{
                list=list.push(hint(if counts==[0,0]{empty}else if done{"Nothing completed yet."}else{"All complete."}))
            }
            return list.push(body).into()
        }
        body.into()
    }
    pub(super) fn pocket_view(&self)->El<'_>{
        let st=&self.pocket;
        let d=&self.reference.data;
        if self.economy.form.is_some() || self.checklist_title.is_some(){
            let editor=if let Some((i,task))=&self.checklist_title{
                let mut view=Column::new().spacing(10);
                if !self.error.is_empty(){view=view.push(text(self.error.clone()).style(appearance::paint(GOLD)))}
                if self.remove==Some(*i){
                    view=view.push(widget_heading("Delete task?")).push(text(task.title.clone()))
                        .push(hint("Restore this task from Settings → Recently Deleted for 30 days."))
                        .push(row![card_action("Cancel",Msg::Remove(None)),crate::keys::button(text("Delete task")).style(button::danger).on_press(Msg::Delete)].spacing(16));
                }else{
                    view=view.push(self.personal_editor(*i,task));
                    if *i<self.planner.tasks.len(){view=view.push(card_action("Delete",Msg::Remove(Some(*i))))}
                }
                view.into()
            }else{self.economy_view()};
            return scrollable(container(editor).width(Fill).padding(iced::Padding{left:12.,right:22.,top:12.,bottom:16.}))
                .width(Fill).height(Fill).id(scrollable::Id::new("main")).into()
        }
        let idx=pocket::selected(d);
        let layout=Layout::read(d,idx);
        let mut tools=row![].spacing(7).align_y(Alignment::Center);
        if st.draft.is_some(){
            tools=tools.push(widget_heading("Customize").size(21)).push(compact_button("Cancel",Cancel)).push(card_action("Save",Pocket(Save)));
        }else{
            tools=tools.push(compact_button("Full view",Full))
                .push(compact_button(if st.folded{"Expand"}else{"Collapse"},Fold))
                .push(crate::keys::checkbox("On top",st.pinned).on_toggle(|v|Pocket(Pin(v))));
        }
        let mut head=column![tools.wrap()].spacing(9);
        if !st.folded && st.draft.is_none(){
            let select=crate::keys::picker(vec![PRESETS[4],PRESETS[0],PRESETS[1],PRESETS[2],PRESETS[3]],Some(PRESETS[idx]),|v|Pocket(Choose(PRESETS.iter().position(|&p|p==v).unwrap_or(0)))).width(Fill).padding(8);
            head=head.push(row![select,card_action("Customize",Pocket(Customize))].spacing(9).align_y(Alignment::Center));
        }
        let mut body=Column::new().spacing(10);
        if !self.store.notice.is_empty(){body=body.push(text(self.store.notice.clone()).style(appearance::paint(GOLD)))}
        if !self.economy.error.is_empty(){body=body.push(text(self.economy.error.clone()).style(appearance::paint(GOLD)))}
        if !self.error.is_empty(){body=body.push(text(self.error.clone()).style(appearance::paint(GOLD)))}
        let glass=layout.glass && !st.folded && st.draft.is_none();
        let mut background=None;
        if let Some(draft)=&st.draft{body=body.push(self.compact_editor(draft))}
        else if st.folded{
            if d["playSessions"]["active"].is_object() && (self.play.fight.is_some() || layout.shown.contains(&0) && !st.watch.running()){
                body=body.push(self.compact_session());
            }else if st.watch.running() || layout.shown.contains(&10) && !layout.closed.contains(&10){
                body=body.push(self.compact_watch());
            }else if let Some(&n)=layout.shown.iter().find(|&&n|self.compact_allowed(n) && n!=0 && !layout.closed.contains(&n)){
                body=body.push(self.compact_widget(n));
            }else{body=body.push(compact_button("Start a session",Plan))}
        }else{
            if glass{
                let art=&d["settings"]["dashboardArt"]["art"];
                let key=scenery::current(d,&self.tasks.who);
                let mut spec=&art[&key];
                if spec.is_null(){spec=&art["default"]}
                let mut picture=self.scenery.cache.images(d,spec,10);
                if picture.sharp.is_none(){picture=self.scenery.cache.images(d,&serde_json::json!({"kind":"blackwood"}),10)}
                background=picture.soft.or(picture.sharp);
            }
            let mut visible=false;
            for &n in &layout.shown{
                if !self.compact_allowed(n){continue}
                visible=true;
                let closed=layout.closed.contains(&n);
                let (name,page)=WIDGETS[n];
                let title=row![image(if n==11{navigation::ledger(navigation::Ledger::Quill,GOLD)}else{navigation::icon(page,GOLD)}).width(20).height(20),
                    text(name).width(Fill).font(crate::typography::HEADING).size(19),
                    text(if closed{"+"}else{"−"}).style(appearance::paint(GOLD)).size(20)].spacing(9).align_y(Alignment::Center);
                let mut panel=column![crate::keys::button(title).width(Fill).padding(2).style(button::text).on_press(Pocket(Collapse(n)))].spacing(9);
                if !closed{panel=panel.push(self.compact_widget(n))}
                let alpha=layout.opacity as f32/100.;
                body=body.push(container(panel).width(Fill).padding(12).style(move|theme|{
                    let mut style=surface(theme,PANEL,EDGE);
                    if glass{let mut color=appearance::palette(theme).map(PANEL);color.a=alpha;style.background=Some(color.into())}
                    style
                }));
            }
            if !visible{body=body.push(hint("Choose Customize to show widgets."))}
        }
        let page=scrollable(container(body).width(Fill).padding(iced::Padding{left:4.,right:16.,top:0.,bottom:6.})).width(Fill).height(Fill).id(scrollable::Id::new("main"));
        let content:El<'_>=if let Some(pic)=background{
            iced::widget::stack![image(pic).width(Fill).height(Fill).content_fit(iced::ContentFit::Cover),scenery_view::shade(35),page].width(Fill).height(Fill).into()
        }else{page.into()};
        column![head,iced::widget::horizontal_rule(1),content].padding(if st.folded{6}else{10}).spacing(7).height(Fill).into()
    }
}
