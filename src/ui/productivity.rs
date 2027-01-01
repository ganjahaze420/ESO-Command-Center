use super::*;
use crate::{checklist, routines};
use iced::widget::{column,progress_bar,text_editor};
use crate::typography::label as txt;

fn action(name:&'static str, msg:Msg)->El<'static> {
    crate::keys::button(crate::typography::button_text(name)).on_press(msg).into()
}
impl App {
    pub(super) fn personal_details<'a>(&'a self,i:usize,t:&'a Entry,line:El<'a>)->El<'a>{
        use checklist::Action::*;
        let send=move |a|Msg::Personal(i,a);
        let n=t.steps.iter().filter(|s|s.done).count();
        let mut status=row![].spacing(10).align_y(Alignment::Center);
        if !t.steps.is_empty() || !t.notes.is_empty() {
            status=status.push(card_action(if t.expanded{"Hide details"}else{"Show details"},send(Expand)));
        }
        if !t.steps.is_empty() {
            status=status.push(txt(format!("{} of {} complete",n,t.steps.len())).style(appearance::paint(SAGE)));
        }
        if !t.due.is_empty() && !t.done {
            let label=match checklist::due(t,crate::economy::timezone(&self.reference.data)) {
                None=>"Use a valid local date and time",
                Some(d) if d<=chrono::Utc::now().timestamp()=>"Overdue",
                _=>"Due",
            };
            status=status.push(txt(format!("{label}  {}",t.due)).style(crate::appearance::paint(GOLD)));
        }
        let mut body=column![line].spacing(12);
        if !t.steps.is_empty() || !t.notes.is_empty() || (!t.due.is_empty() && !t.done) {
            body=body.push(status.wrap());
        }
        if !t.steps.is_empty(){body=body.push(meter(100.*n as f32/t.steps.len() as f32,SAGE));}
        if t.expanded {
            if !t.notes.is_empty(){body=body.push(txt(t.notes.as_str()).style(appearance::paint(MUTED)));}
            for (j,step) in t.steps.iter().enumerate() {
                body=body.push(container(crate::keys::checkbox(step.title.as_str(),step.done)
                    .on_toggle(move |done|send(Check(j,done))).width(Fill)).padding([0,14]));
            }
        }
        body.into()
    }
    pub(super) fn personal_editor<'a>(&'a self,i:usize,t:&'a Entry)->El<'a>{
        use checklist::Action::*;
        let send=move |a|Msg::Personal(i,a);
        let mut info=column![label("Task title"),
            text_input("Task title",&t.title).padding(10).on_input(Msg::TaskTitle),
            label("Notes")].spacing(10);
        if let Some((_,editor))=&self.task_note {
            info=info.push(text_editor(editor).height(120).padding(12).wrapping(iced::advanced::text::Wrapping::WordOrGlyph).on_action(move |x|send(Notes(x))));
        }
        let mut body=column![editor_heading(1,if i==self.planner.tasks.len() {"New task"} else {"Edit task"},self.scheme().gold),card(info)].spacing(16);
        let mut steps=column![row![widget_heading("Subtasks"),horizontal_space(),
            card_action("+ Add subtask",send(Add))].align_y(Alignment::Center)].spacing(10);
        for (j,s) in t.steps.iter().enumerate() {
                let move_button = |name: &'static str, target: Option<usize>| {
                    crate::keys::button(crate::typography::button_text(name))
                        .style(button::text).width(68)
                        .on_press_maybe(target.map(|to|send(Move(j,to))))
                };
                if self.pocket.full.is_some(){
                    steps=steps.push(row![
                        crate::keys::checkbox("",s.done).on_toggle(move |b|send(Check(j,b))),
                        text_input("Subtask",&s.title).on_input(move |x|send(Title(j,x))).padding(8)
                    ].spacing(8).align_y(Alignment::Center)).push(row![
                        move_button("Up",j.checked_sub(1)),
                        move_button("Down",(j+1<t.steps.len()).then_some(j+1)),
                        card_action("Delete",send(Delete(j)))
                    ].spacing(8).wrap());
                    continue
                }
                steps=steps.push(row![
                    crate::keys::checkbox("",s.done).on_toggle(move |b|send(Check(j,b))),
                    text_input("Subtask",&s.title).on_input(move |x|send(Title(j,x))).padding(9),
                    move_button("Up",j.checked_sub(1)),
                    move_button("Down",(j+1<t.steps.len()).then_some(j+1)),
                    card_action("Delete",send(Delete(j)))
                ].spacing(8).align_y(Alignment::Center));
            }
        body=body.push(card(steps));
        if !t.due.is_empty() {body=body.push(txt(format!("Reminder  ·  {}",t.due)).style(appearance::paint(GOLD)));}
            if let Some(clock)=self.reminder.as_ref().filter(|c|c.task==i) {
                let options=|end| (0..end).map(|n|format!("{n:02}")).collect::<Vec<_>>();
                body=body.push(txt(format!("Reminder  ·  {}  ·  24-hour clock",crate::setup::zone(&self.reference.data["settings"]))))
                    .push(row![text_input("YYYY-MM-DD",&clock.day).padding(7).on_input(move |s|send(Date(s))),
                        crate::keys::picker(options(24),Some(clock.hour.clone()),move |h|send(Hour(h))).padding(7),
                        txt(":"),
                        crate::keys::picker(options(60),Some(clock.minute.clone()),move |m|send(Minute(m))).padding(7)
                    ].align_y(Alignment::Center).spacing(7))
                    .push(row![action("Schedule",send(Due(clock.stamp()))),action("Cancel",send(Cancel))].spacing(8));
            } else {
                let mut tools=row![card_action(if t.due.is_empty(){"Set reminder"}else{"Edit reminder"},send(Schedule))].spacing(8);
                if !t.due.is_empty(){tools=tools.push(card_action("Clear reminder",send(Due(String::new()))));}
                body=body.push(tools);
            }
        body.push(editor_actions(Msg::CancelTaskTitle,Msg::SaveTaskTitle,!t.title.trim().is_empty() && self.reminder.is_none())).into()
    }
}

impl App {
    pub(super) fn routine_panel(&self, small:bool)->El<'static>{
        use routines::Action::*;
        use routines::Edit as Change;
        let send=Msg::Routine;
        let data=&self.reference.data;
        let b=match routines::board(data){Ok(b)=>b,Err(e)=>return card(txt(e))};
        let settings=&data["settings"];
        let selected=|i|routines::included(data,i);
        let mut visible=b.clone();
        let mut count=0;
        for (i,c) in visible.iter_mut().enumerate(){
            if selected(i){count+=1;}else{c.activities.clear();}
        }
        let (complete,done,total)=routines::totals(&visible);
        let pct=done as f32/total.max(1) as f32;
        let summary=format!("{complete}/{count} companions  ·  {done}/{total} activities  ·  {} left",total-done);
        if small {
            return card(column![label("COMPANION DAILIES"),txt(summary),
                progress_bar(0.0..=1.,pct).height(8),action("View activities",send(Show(true)))].spacing(9));
        }
        let quiet=|s:&'static str,m|crate::keys::button(crate::typography::button_text(s)).on_press(send(m)).style(button::text);
        let title=|i:usize|routines::profile(data,i).map(|(_,p)|crate::companions::val(p,"name"))
            .filter(|n|!n.is_empty()).unwrap_or(routines::ROSTER[i].1).to_owned();
        if let Some((idx,_,c))=&self.routines.draft{
            let i=*idx;
            let edit=move |e|send(Edit(i,e));
            let mut editor=column![
                txt(format!("{}  ·  Edit list",title(i))).size(22),
                txt("Rename, reorder or remove activities. Checkmarks and pins follow each activity.").size(15).style(crate::appearance::paint(MUTED)),
            ].spacing(12);
            if !self.routines.warning.is_empty(){editor=editor.push(txt(self.routines.warning.clone()).style(crate::appearance::paint(GOLD)));}
            for (j,a) in c.activities.iter().enumerate(){
                let mut r=row![text_input("Activity",&a.title).padding(8).on_input(move |s|edit(Change::Title(j,s)))].align_y(Alignment::Center).spacing(6);
                if j>0 {r=r.push(quiet("Up",Edit(i,Change::Move(j,j-1))));}
                if j+1<c.activities.len(){r=r.push(quiet("Down",Edit(i,Change::Move(j,j+1))));}
                editor=editor.push(r.push(card_action("Delete",edit(Change::Delete(j)))));
            }
            let ideas=[routines::IDEAS[i],"Review personal quest progress","Level a companion skill","Review gear and skills","Test combat performance","Complete a delve"]
                .into_iter().filter(|s|!c.activities.iter().any(|a|a.title.trim().eq_ignore_ascii_case(s))).map(String::from).collect::<Vec<_>>();
            editor=editor.push(row![action("+ Add activity",edit(Change::Add)),
                crate::keys::picker(ideas,None::<String>,move |s|send(Suggest(s))).placeholder("Add a suggestion").padding(7)].spacing(10).wrap())
                .push(label("Routine notes · kept after daily reset"))
                .push(text_input("Optional notes",&c.notes).padding(9).on_input(move |s|edit(Change::Notes(s))));
            return card(editor.push(row![action("Save changes",send(Save)),card_action("Cancel",send(Cancel))].spacing(10)));
        }
        let reset=if settings["autoReset"]==false{"Automatic reset off".into()}else{
            cycles::countdowns(settings,chrono::Utc::now()).map(|t|format!("Reset in {}h {:02}m",t[0]/3600,t[0]/60%60)).unwrap_or_else(|_|"Reset unavailable".to_string())
        };
        let mut out=column![
            row![widget_heading("Today"),horizontal_space(),
                txt(reset).size(15).style(crate::appearance::paint(GOLD)),
                card_action(if self.routines.manage{"Done"}else{"Manage companions"},send(Manage))].spacing(10).align_y(Alignment::Center),
            txt(summary).size(16).style(crate::appearance::paint(MUTED)),
            progress_bar(0.0..=1.,pct).height(7)
        ].spacing(12);
        if self.routines.manage {
            let mut options=column![txt("Show these companions in Dailies and on the Dashboard. Hidden routines keep their data."),
                txt("Unlocked is a personal filter. Adjust it here without changing your roster.")].spacing(12);
            for i in 0..8{
                options=options.push(row![crate::keys::checkbox(title(i),selected(i)).width(Fill).on_toggle(move|on|send(Include(i,on))),
                    crate::keys::checkbox("Unlocked",routines::unlocked(data,i)).on_toggle(move|on|send(Unlock(i,on)))].spacing(12));
            }
            options=options.push(crate::keys::checkbox("Collapse a routine when completed",settings["routineCollapse"]==true).on_toggle(move|on|send(Auto(on))));
            if self.routines.confirm {
                options=options.push(txt("Clear all activity checkmarks, including hidden companions? Notes and activities will stay saved."))
                    .push(row![action("Cancel",send(Ask(false))),card_action("Clear checkmarks",send(Reset))].spacing(10));
            }else{options=options.push(quiet("Reset all activities",Ask(true)));}
            return out.push(card(options)).into()
        }
        let filter=settings["routineFilter"].as_u64().filter(|f|*f<5).unwrap_or(0) as usize;
        let mut filters=iced::widget::Row::new().spacing(7);
        for (i,name) in ["All","Incomplete","Completed","Favorites","Unlocked"].into_iter().enumerate(){
            let mut btn=crate::keys::button(crate::typography::button_text(name)).padding([9,16]).on_press(send(Filter(i)));
            if i!=filter {btn=btn.style(|theme,status| {
                let p=appearance::palette(theme);
                button::Style{background:Some(if status==button::Status::Hovered {p.active}else{p.bg}.into()),
                    text_color:p.ink,border:Border{color:p.map(EDGE),width:1.,radius:8.into()},..Default::default()}
            });}
            filters=filters.push(btn);
        }
        let open=b.iter().enumerate().any(|(i,c)|selected(i)&&!c.expanded);
        out=out.push(filters.push(quiet(if open{"Expand all"}else{"Collapse all"},ExpandAll(open))).wrap());
        let mut cards=Vec::new();
        for (i,c) in b.iter().enumerate(){
            let profile=routines::profile(data,i);
            if !selected(i)||match filter{
                1=>c.complete(),2=>!c.complete(),3=>!profile.is_some_and(|(_,p)|p["favorite"]==true),
                4=>!routines::unlocked(data,i),_=>false,
            }{continue}
            let edit=move |e|send(Edit(i,e));
            let (n,z)=c.progress();
            let mut meta=routines::ROSTER[i].2.to_string();
            let mut head=row![].spacing(9).align_y(Alignment::Center);
            if let Some((index,p))=profile{
                let val=|k|crate::companions::val(p,k);
                if !val("level").is_empty(){meta.push_str(&format!(" · Lv. {}",val("level")));}
                if !val("rapport").is_empty(){meta.push_str(&format!(" · {}",val("rapport")));}
                head=head.push(crate::keys::button(super::companion_view::face(p,self.companions.photos.get(val("id")),if self.compact(){54.}else{84.}))
                    .on_press(send(Profile(index))).padding(0).style(button::text));
            }
            let color=if c.complete(){SAGE}else{INK};
            head=head.push(crate::keys::button(column![txt(title(i)).font(crate::typography::HEADING).size(crate::typography::px(28)).style(crate::appearance::paint(color)),
                txt(meta).size(17).style(crate::appearance::paint(MUTED))].spacing(4))
                .width(Fill).padding(1).style(button::text).on_press(edit(Change::Expand)));
            let wide=self.window_width>=1150. && crate::typography::px(16)<=18.;
            if wide && z>0 && !c.complete(){
                head=head.push(container(meter(100.*n as f32/z as f32,SAGE)).width(230));
            }
            head=head
                .push(txt(if c.complete(){"✓ Done".into()}else{format!("{n}/{z}")}).style(crate::appearance::paint(color)))
                .push(quiet(if c.expanded{"⌃"}else{"⌄"},Edit(i,Change::Expand)));
            let mut body=column![head].spacing(14);
            if !wide && z>0 {body=body.push(meter(100.*n as f32/z as f32,SAGE));}
            if c.expanded {
                for (j,a) in c.activities.iter().enumerate(){
                    body=body.push(iced::widget::horizontal_rule(1)).push(row![
                        crate::keys::checkbox(a.title.clone(),a.done).width(Fill).on_toggle(move |x|edit(Change::Done(j,x))),
                        quiet(if c.pins.contains(&j){"Unpin"}else{"Pin"},Edit(i,Change::Pin(j)))
                    ].spacing(6).align_y(Alignment::Center));
                }
            }
            let entering = self.routines.adding == Some(i);
            if !entering {
                let action = if !self.routines.pending[i].is_empty() { "Resume draft" }
                    else if z == 0 { "+ Add first daily" } else { "+ Add daily" };
                body = body.push(quiet(action, ToggleEntry(i)));
            } else {
                body=body.push(iced::widget::horizontal_rule(1));
                let pending=&self.routines.pending[i];
                let add=send(AddDaily(i));
                let mut submit=crate::keys::button(crate::typography::button_text("Add daily")).padding([9,12]);
                if !pending.trim().is_empty(){submit=submit.on_press(add.clone());}
                let input=text_input("What do you want to do?",pending)
                    .on_input(move |s|send(TypeDaily(i,s))).on_submit(add).padding(10).width(Fill);
                body=body.push(row![input,submit].spacing(8).align_y(Alignment::Center));
                let ideas=[routines::IDEAS[i],"Review personal quest progress","Level a companion skill","Review gear and skills","Test combat performance","Complete a delve"]
                    .into_iter().filter(|s|!c.activities.iter().any(|a|a.title.trim().eq_ignore_ascii_case(s)))
                    .map(String::from).collect::<Vec<_>>();
                let mut shortcuts=row![crate::keys::checkbox("Pin to Dashboard",self.routines.pin_new[i])
                    .on_toggle(move|on|send(PinNew(i,on)))].align_y(Alignment::Center).spacing(10);
                if !ideas.is_empty(){
                    shortcuts=shortcuts.push(crate::keys::picker(ideas,None::<String>,move|s|send(TypeDaily(i,s)))
                        .placeholder("Suggestions").padding(6));
                }
                body=body.push(shortcuts.push(quiet("Hide entry",ToggleEntry(i))).wrap());
                if !self.routines.add_error[i].is_empty(){
                    body=body.push(txt(self.routines.add_error[i].clone()).style(crate::appearance::paint(iced::color!(0xff9d94))));
                }
            }
            if c.expanded {
                let mut bar=row![quiet("Edit list",Begin(i))].spacing(6).align_y(Alignment::Center);
                if !c.notes.trim().is_empty(){bar=bar.push(quiet(if self.routines.note==Some(i){"Hide notes"}else{"Notes"},Note(i)));}
                if n<z{bar=bar.push(quiet("Check all",Edit(i,Change::All)));}
                if profile.is_some(){bar=bar.push(quiet(if self.routines.more==Some(i){"Less"}else{"More"},More(i)));}
                body=body.push(bar.wrap());
                if self.routines.note==Some(i)&&!c.notes.trim().is_empty(){body=body.push(txt(c.notes.clone()));}
                if let Some((index,p))=profile.filter(|_|self.routines.more==Some(i)){
                    body=body.push(row![quiet("Profile and builds",Profile(index)),quiet("New journal test",Journal(crate::companions::val(p,"id").into()))].spacing(8).wrap());
                }
            }
            cards.push(card(body));
        }
        if cards.is_empty(){out=out.push(txt("No matching routines. Try All or Manage companions."));}
        for routine in cards {out=out.push(routine);}
        out.into()
    }
}
