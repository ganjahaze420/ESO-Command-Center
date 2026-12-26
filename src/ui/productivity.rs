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
        let mut status=row![action(if t.expanded{"Collapse"}else{"Expand"},send(Expand)),
            txt(format!("{n}/{} steps",t.steps.len()))].spacing(10).align_y(Alignment::Center);
        if !t.due.is_empty() && !t.done {
            let label=match checklist::due(t,crate::economy::timezone(&self.reference.data)) {
                None=>"Use a valid local date and time",
                Some(d) if d<=chrono::Utc::now().timestamp()=>"Overdue",
                _=>"Due",
            };
            status=status.push(txt(format!("{label}  {}",t.due)).style(crate::appearance::paint(GOLD)));
        }
        let mut body=column![line,status].spacing(9);
        if t.expanded {
            let editing=self.task_note.as_ref().filter(|(j,_)|*j==i);
            body=body.push(row![action("Add subtask",send(Add)),
                action(if editing.is_some(){"Done editing notes"}else{"Edit notes"},send(EditNotes))].spacing(8));
            if let Some((_,editor))=editing {
                body=body.push(text_editor(editor).height(105).padding(8).on_action(move |x|send(Notes(x))));
            } else if !t.notes.is_empty() {body=body.push(txt(t.notes.as_str()));}
            for (j,s) in t.steps.iter().enumerate() {
                let mut r=row![crate::keys::checkbox(format!("{}",j+1),s.done).on_toggle(move |b|send(Check(j,b))),
                    text_input("Subtask",&s.title).on_input(move |x|send(Title(j,x))).padding(6)].spacing(6).align_y(Alignment::Center);
                if j>0 { r=r.push(action("Up",send(Move(j,j-1)))); }
                if j+1<t.steps.len(){ r=r.push(action("Down",send(Move(j,j+1)))); }
                body=body.push(r.push(action("Delete",send(Delete(j)))));
            }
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
                let mut tools=row![action(if t.due.is_empty(){"Set reminder"}else{"Edit reminder"},send(Schedule))].spacing(8);
                if !t.due.is_empty(){tools=tools.push(action("Clear reminder",send(Due(String::new()))));}
                body=body.push(tools);
            }
        }
        body.into()
    }
}

impl App {
    pub(super) fn routine_panel(&self, small:bool)->El<'static>{
        use routines::Action::*;
        use routines::Edit as Change;
        let send=Msg::Routine;
        let data=&self.reference.data;
        let b=match routines::board(data){Ok(b)=>b,Err(e)=>return card(txt(e))};
        let (complete,done,total)=routines::totals(&b);
        let pct=100.*done as f32/total.max(1) as f32;
        if small {
            return card(column![label("COMPANION DAILIES"),txt(format!("{complete}/8 companions  ·  {done}/{total} activities")),
                progress_bar(0.0..=100.,pct).height(8),action("View activities",send(Show(true)))].spacing(9));
        }
        let tile=|title:&'static str,value:String|container(card(column![label(title),txt(value).size(crate::typography::px(20))].spacing(6))).width(Fill);
        let mut out=column![
            row![action("‹ Dailies",send(Show(false))),horizontal_space(),action("Reset activities",send(Ask(true)))].spacing(8),
            txt("Companion Dailies").size(crate::typography::px(24)),
            row![tile("Companions",format!("{complete} / 8")),tile("Activities",format!("{done} / {total}")),tile("Overall",format!("{pct:.0}%"))].spacing(10),
            progress_bar(0.0..=100.,pct).height(10),
            txt("Choose any companions. Daily resets keep your activities and notes.")
        ].spacing(12);
        if self.routines.confirm {
            out=out.push(card(column![txt("Clear all companion activity checkmarks? Notes and activities stay saved."),
                row![action("Cancel",send(Ask(false))),action("Clear checkmarks",send(Reset))].spacing(10)].spacing(10)));
        }
        let mut filters=iced::widget::Row::new().spacing(9);
        for (i,name) in ["All companions","Pending","Completed"].into_iter().enumerate(){
            let mut btn=crate::keys::button(crate::typography::button_text(name)).on_press(send(Filter(i)));
            if i!=self.routines.filter {btn=btn.style(button::secondary);}
            filters=filters.push(btn);
        }
        out=out.push(filters);
        let mut shown=0;
        for (i,c) in b.iter().enumerate(){
            if matches!((self.routines.filter,c.complete()),(1,true)|(2,false)){continue}
            shown+=1;
            let (id,name,class)=routines::ROSTER[i];
            let edit=move |e|send(Edit(i,e));
            let (n,z)=c.progress();
            let mut body=column![
                row![column![txt(name).size(crate::typography::px(19)),txt(class).style(crate::appearance::paint(MUTED))].width(Fill),
                    txt(format!("{n} / {z}")),action(if c.expanded{"Collapse"}else{"Expand"},edit(Change::Expand))].align_y(Alignment::Center).spacing(10),
                progress_bar(0.0..=1.,n as f32/z.max(1) as f32).height(7)
            ].spacing(10);
            if c.expanded {
                for (j,a) in c.activities.iter().enumerate(){
                    let mut r=row![crate::keys::checkbox((j+1).to_string(),a.done).on_toggle(move |x|edit(Change::Done(j,x))),
                        text_input("Activity",&a.title).padding(7).on_input(move |s|edit(Change::Title(j,s)))].align_y(Alignment::Center).spacing(7);
                    if j>0 {r=r.push(action("Up",edit(Change::Move(j,j-1))));}
                    if j+1<z {r=r.push(action("Down",edit(Change::Move(j,j+1))));}
                    body=body.push(r.push(action("Remove",edit(Change::Delete(j)))));
                }
                let mut tools=row![action("Add activity",edit(Change::Add))].spacing(8);
                if z>0 {tools=tools.push(action("Complete all activities",edit(Change::All)));}
                body=body.push(tools).push(text_input("Daily notes · retained after reset",&c.notes).padding(8).on_input(move |s|edit(Change::Notes(s))));
                if let Some((index,profile))=crate::companions::rows(data,"companions").iter().enumerate().find(|(_,v)|v["id"]==id||v["name"]==name) {
                    body=body.push(row![action("Profile and builds",send(Profile(index))),
                        action("New journal test",send(Journal(crate::companions::val(profile,"id").into())))].spacing(8));
                }
            }
            out=out.push(card(body));
        }
        if shown==0 {out=out.push(txt("No companions match this filter."));}
        out.into()
    }
}
