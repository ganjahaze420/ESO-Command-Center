use crate::{App,Entry,economy::timezone,sounds};
use chrono::{NaiveDateTime,TimeZone,Utc};
use iced::widget::text_editor;

#[derive(Debug,Clone)]
pub enum Action {
    Expand, EditNotes, Notes(text_editor::Action), Due(String),
    Add, Title(usize,String), Check(usize,bool), Move(usize,usize), Delete(usize),
}
pub fn due(t:&Entry, tz:chrono_tz::Tz) -> Option<i64> {
    let local = NaiveDateTime::parse_from_str(t.due.trim(), "%Y-%m-%d %H:%M").ok()?;
    tz.from_local_datetime(&local).earliest().map(|dt|dt.timestamp())
}
fn overdue(t:&Entry,tz:chrono_tz::Tz,now:i64)->bool {
    !t.done && due(t,tz).is_some_and(|d|d<=now)
}
impl App {
    pub fn overdue_count(&self)->usize {
        let tz=timezone(&self.reference.data);
        let now=Utc::now().timestamp();
        self.planner.tasks.iter().filter(|t|overdue(t,tz,now)).count()
    }
    pub fn check_due(&mut self) {
        let Some(path)=&self.path else {return};
        let tz=timezone(&self.reference.data);
        let now=Utc::now().timestamp();
        let mut pending=None;
        for (i,t) in self.planner.tasks.iter().enumerate() {
            if !t.notified && overdue(t,tz,now) {
                pending.get_or_insert_with(||self.planner.clone()).tasks[i].notified=true;
            }
        }
        if let Some(next)=pending {
            if let Err(e)=next.save_checked(path,&self.planner) {
                self.error=format!("Reminder could not be recorded ({e}).");
                return;
            }
            self.planner=next;
            sounds::notify(&self.reference.data,sounds::Cue::Reminder);
        }
    }
    pub fn personal_change(&mut self,i:usize,t:&mut Entry,a:&Action)->bool {
        use Action::*;
        match a {
            Expand=>t.expanded = !t.expanded,
            EditNotes=>{
                self.task_note=if self.task_note.as_ref().is_some_and(|(j,_)|*j==i) {
                    None
                } else { Some((i,text_editor::Content::with_text(&t.notes))) };
                return false;
            }
            Notes(action)=>{
                let Some((_,editor))=self.task_note.as_mut().filter(|(j,_)|*j==i) else {return false};
                editor.perform(action.clone());
                let notes=editor.text();
                if notes==t.notes {return false}
                t.notes=notes;
            }
            Due(x)=>{ t.due=x.clone(); t.notified=false; }
            Add=>{t.steps.push(Default::default());t.done=false;}
            Title(j,x) if *j<t.steps.len()=>t.steps[*j].title=x.clone(),
            Move(j,k) if *j<t.steps.len() && *k<t.steps.len()=>t.steps.swap(*j,*k),
            Check(j,b) if *j<t.steps.len()=> {
                t.steps[*j].done = *b;
                t.done=t.steps.iter().all(|s|s.done);
            }
            Delete(j) if *j<t.steps.len()=> {
                t.steps.remove(*j);
                if !t.steps.is_empty() { t.done=t.steps.iter().all(|s|s.done); }
            }
            _=>return false
        }
        true
    }
}

#[test]
fn historical_planner_and_local_reminders() {
    let p:crate::Planner=serde_json::from_str(r#"{"tasks":[{"title":"old","done":false}]}"#).unwrap();
    let mut t=p.tasks[0].clone();
    assert!(t.steps.is_empty() && !t.expanded);
    let tz=chrono_tz::America::New_York;
    t.due="2026-03-08 02:30".into();
    assert!(due(&t,tz).is_none());
    t.due="2026-12-01 15:30".into();
    let at=due(&t,tz).unwrap();
    assert!(!overdue(&t,tz,at-1));
    assert!(overdue(&t,tz,at));
    t.done=true;
    assert!(!overdue(&t,tz,at+1));
}
