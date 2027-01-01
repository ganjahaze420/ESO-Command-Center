use crate::{
    companions::{rows, val},
    store::Result,
    tasks::num,
    App, Msg,
};
use chrono::Utc;
use iced::{
    widget::{scrollable, text_editor},
    window, Task,
};
use serde_json::{json, Value};
use std::time::Instant;
pub const TYPES: [&str; 7] = [
    "Achievement",
    "Collection",
    "Gear Collection",
    "Motif Collection",
    "Antiquities",
    "Zone Completion",
    "Custom Goal",
];
pub const STATUSES: [&str; 4] = ["Active", "Nearly done", "Completed", "All"];
pub const PRIORITIES: [&str; 3] = ["Low", "Normal", "High"];
pub fn linked(t: &Value) -> bool {
    t["progressMode"] == "linked"
}
pub fn manual(t: &Value) -> i64 {
    num(&t["current"]).max(0)
}
pub fn target(t: &Value) -> i64 {
    num(&t["target"]).max(1)
}
pub fn checked(t: &Value) -> usize {
    rows(t, "checklist")
        .iter()
        .filter(|m| m["completed"] == true)
        .count()
}
pub fn current(t: &Value) -> i64 {
    manual(t).saturating_add(if linked(t) { checked(t) as i64 } else { 0 })
}
pub fn done(t: &Value) -> bool {
    let ms = rows(t, "checklist");
    current(t) >= target(t) || !ms.is_empty() && checked(t) == ms.len()
}
pub fn nearly_done(t: &Value) -> bool {
    let n = rows(t, "checklist").len();
    !done(t)
        && (3 * i128::from(current(t)) >= 2 * i128::from(target(t))
            || (!linked(t) && n > 0 && 3 * checked(t) >= 2 * n))
}
pub fn percent(t: &Value) -> f32 {
    if done(t) {
        return 100.;
    }
    let count = rows(t, "checklist").len();
    let n = (100. * current(t) as f64 / target(t) as f64).round();
    if !linked(t) && count > 0 {
        n.max((100. * checked(t) as f64 / count as f64).round())
            .min(99.) as f32
    } else {
        n.min(99.) as f32
    }
}
pub fn owner<'a>(t: &'a Value, d: &'a Value) -> &'a str {
    if t["scope"] != "character" {
        return "Account-wide";
    }
    rows(d, "characters")
        .iter()
        .find(|c| c["id"] == t["characterId"])
        .map(|c| val(c, "name"))
        .unwrap_or_else(|| match val(t, "character") {
            "" => "Unspecified",
            name => name,
        })
}
fn id() -> String {
    format!(
        "ach_{}",
        Utc::now().timestamp_nanos_opt().unwrap_or_default()
    )
}
fn sync(t: &mut Value, before: bool, date: &str) -> bool {
    let complete = done(t);
    t["completed"] = json!(complete);
    if !complete {
        t["completedAt"] = json!("")
    } else if !before || val(t, "completedAt").is_empty() {
        t["completedAt"] = json!(date)
    }
    complete && !before
}
#[derive(Debug, Clone)]
pub enum Action {
    Filter(&'static str, String),
    Clear,
    Edit(Option<usize>),
    Set(&'static str, String),
    Notes(text_editor::Action),
    Add,
    Title(usize, String),
    Check(usize),
    Shift(usize, usize),
    Remove(usize),
    Save,
    Cancel,
    Delete(usize),
    Confirm,
    Complete(usize),
    Toggle(usize, usize),
    Adjust(usize, i64),
    Move(usize, usize),
    Leave(Option<usize>, Option<window::Id>),
    Discard,
    Keep,
    Frame,
}
use Action::*;
#[derive(Default)]
pub struct State {
    pub filters: Value,
    pub draft: Value,
    pub notes: text_editor::Content,
    pub index: Option<usize>,
    original: Value,
    pub delete: Option<usize>,
    pub error: String,
    pub leave: Option<Action>,
    pub celebration: Option<Instant>,
}
fn milestone(t: &mut Value, i: usize) -> Result<&mut Value> {
    t["checklist"]
        .get_mut(i)
        .filter(|m| m.is_object())
        .ok_or("Milestone unavailable.".into())
}
fn toggle(t: &mut Value, i: usize) -> Result<()> {
    let m = milestone(t, i)?;
    m["completed"] = json!(m["completed"] != true);
    Ok(())
}
fn number(x: &Value, min: i64) -> Result<i64> {
    x.as_i64()
        .or_else(|| x.as_str()?.trim().parse().ok())
        .filter(|n| *n >= min)
        .ok_or(
            "Enter whole numbers. Progress must be at least zero and the target at least one."
                .into(),
        )
}
impl State {
    pub fn editing(&self) -> bool {
        self.draft.is_object()
    }
    pub fn celebrating(&self) -> bool {
        self.celebration.is_some()
    }
    pub fn close(&mut self) {
        self.draft = Value::Null;
        self.original = Value::Null;
        self.index = None;
        self.delete = None;
        self.leave = None;
        self.error.clear();
        self.celebration = None;
        self.notes = Default::default()
    }
    pub fn filter(&self, k: &str) -> &str {
        let x = val(&self.filters, k);
        if k == "status" && x.is_empty() {
            "Active"
        } else {
            x
        }
    }
    pub fn visible(&self, t: &Value, d: &Value) -> bool {
        let status = match self.filter("status") {
            "Completed" => done(t),
            "Active" => !done(t),
            "Nearly done" => nearly_done(t),
            _ => true,
        };
        if !status {
            return false;
        }
        for k in ["type", "category", "priority"] {
            if !self.filter(k).is_empty() && t[k] != self.filter(k) {
                return false;
            }
        }
        if !self.filter("owner").is_empty() && self.filter("owner") != owner(t, d) {
            return false;
        }
        let q = self.filter("q").trim().to_lowercase();
        q.is_empty()
            || owner(t, d).to_lowercase().contains(&q)
            || ["title", "type", "category", "notes", "scope"]
                .iter()
                .any(|k| val(t, k).to_lowercase().contains(&q))
            || rows(t, "checklist")
                .iter()
                .any(|m| val(m, "title").to_lowercase().contains(&q))
    }
    fn edit(&mut self, d: &Value, i: Option<usize>) -> Result<()> {
        let mut t = if let Some(i) = i {
            rows(d, "achievements")
                .get(i)
                .ok_or("Tracker unavailable.")?
                .clone()
        } else {
            json!({"id":id(),"title":"","type":"Achievement","category":"General","scope":"account","priority":"Normal","current":0,"target":1,"progressMode":"independent","checklist":[]})
        };
        if !t.is_object() {
            return Err("Invalid tracker.".into());
        }
        self.original = t.clone();
        if t["checklist"].is_null() {
            t["checklist"] = json!([])
        }
        if !t["checklist"].is_array() || rows(&t, "checklist").iter().any(|v| !v.is_object()) {
            return Err("Invalid milestone list. Original record retained.".into());
        }
        for (k, x) in [
            ("type", "Achievement"),
            ("category", "General"),
            ("priority", "Normal"),
            ("scope", "account"),
        ] {
            if val(&t, k).is_empty() {
                t[k] = json!(x)
            }
        }
        t["character"] = json!(if t["scope"] == "character" {
            owner(&t, d)
        } else {
            ""
        });
        t["current"] = json!(manual(&t).to_string());
        t["target"] = json!(target(&t).to_string());
        self.notes = text_editor::Content::with_text(val(&t, "notes"));
        self.index = i;
        self.draft = t;
        Ok(())
    }
    fn finish(&self, d: &Value) -> Result<Value> {
        let mut t = self.draft.clone();
        if val(&t, "title").trim().is_empty() {
            return Err("Enter a tracker title.".into());
        }
        t["title"] = json!(val(&t, "title").trim());
        t["current"] = json!(number(&t["current"], 0)?);
        t["target"] = json!(number(&t["target"], 1)?);
        if val(&t, "id").is_empty() {
            t["id"] = json!(id())
        }
        if t["scope"] == "character" {
            let name = val(&t, "character").trim().to_owned();
            if name.is_empty() {
                return Err("Choose a character or enter a character name.".into());
            }
            let cid = rows(d, "characters")
                .iter()
                .find(|c| c["name"] == name)
                .map(|v| v["id"].clone())
                .unwrap_or(json!(""));
            t["character"] = json!(name);
            t["characterId"] = cid
        } else {
            t["character"] = json!("");
            t["characterId"] = json!("")
        }
        for m in t["checklist"]
            .as_array_mut()
            .ok_or("Invalid milestone list.")?
        {
            let name = val(m, "title").trim();
            if name.is_empty() {
                return Err("Name or remove each blank milestone before saving.".into());
            }
            m["title"] = json!(name);
            if val(m, "id").is_empty() {
                m["id"] = json!(id())
            }
        }
        Ok(t)
    }
    fn act(&mut self, app: &mut App, a: Action) -> Result<Task<Msg>> {
        let top = || {
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        };
        if matches!(a, Frame) {
            if self
                .celebration
                .is_some_and(|x| x.elapsed().as_secs_f32() >= 1.7)
            {
                self.celebration = None
            }
            return Ok(Task::none());
        }
        self.error.clear();
        if !app.store.blocked {
            app.store.notice.clear()
        }
        let d = &app.reference.data;
        match a {
            Frame => return Ok(Task::none()),
            Filter(k, x) => {
                self.filters[k] = json!(x);
                return Ok(Task::none());
            }
            Clear => self.filters = Value::Null,
            Edit(i) => {
                self.close();
                self.edit(d, i)?
            }
            Set(k, x) => {
                self.draft[k] = json!(x);
                return Ok(Task::none());
            }
            Notes(x) => {
                self.notes.perform(x);
                self.draft["notes"] = json!(self.notes.text());
                return Ok(Task::none());
            }
            Title(i, x) => {
                milestone(&mut self.draft, i)?["title"] = json!(x);
                return Ok(Task::none());
            }
            Check(i) => {
                toggle(&mut self.draft, i)?;
                if self.draft["checklist"][i]["completed"] == false {
                    crate::sounds::notify(d, crate::sounds::Cue::Undo)
                }
                return Ok(Task::none());
            }
            Add | Remove(_) | Shift(..) => {
                let ms = self.draft["checklist"]
                    .as_array_mut()
                    .ok_or("No milestone list.")?;
                match a {
                    Add => ms.push(json!({"id":id(),"title":"","completed":false})),
                    Remove(i) if i < ms.len() => {
                        ms.remove(i);
                    }
                    Shift(i, j) if i < ms.len() && j < ms.len() => ms.swap(i, j),
                    _ => {}
                }
                return Ok(Task::none());
            }
            Delete(i) => {
                self.delete = Some(i);
                self.original = rows(d, "achievements")
                    .get(i)
                    .ok_or("Tracker unavailable.")?
                    .clone()
            }
            Cancel => self.close(),
            Leave(..) => self.leave = Some(a),
            Keep => self.leave = None,
            Discard => {
                let leave = self.leave.take();
                self.close();
                if let Some(Leave(p, w)) = leave {
                    if let Some(id) = w {
                        return Ok(window::close(id));
                    }
                    if let Some(page) = p {
                        return Ok(app.update(Msg::Page(page)));
                    }
                }
            }
            Save | Confirm | Complete(..) | Toggle(..) | Adjust(..) | Move(..) => {
                let mut next = d.clone();
                if next["achievements"].is_null() {
                    next["achievements"] = json!([])
                }
                let list = next["achievements"]
                    .as_array_mut()
                    .ok_or("Invalid tracker collection.")?;
                let date = Utc::now()
                    .with_timezone(&crate::economy::timezone(d))
                    .date_naive()
                    .to_string();
                let mut celebration = false;
                let mut milestone_cue = None;
                let mut notice = "Progress saved.".to_owned();
                let mut reset = false;
                match a {
                    Confirm => {
                        let i = self.delete.ok_or("Choose a tracker first.")?;
                        if list.get(i) != Some(&self.original) {
                            return Err("Tracker changed. Reopen it.".into());
                        }
                        let removed=list.remove(i);
                        crate::recovery::keep(&mut next,"achievements",i,removed)?;
                        notice=crate::recovery::HELP.into()
                    }
                    Move(i, j) => {
                        if i >= list.len() || j >= list.len() {
                            return Err("Tracker unavailable.".into());
                        }
                        list.swap(i, j);
                        notice = "Tracker order saved.".into()
                    }
                    _ => {
                        let mut t;
                        let index;
                        if matches!(a, Save) {
                            t = self.finish(d)?;
                            index = self.index;
                            if let Some(i) = index {
                                if list.get(i) != Some(&self.original) {
                                    return Err("Tracker changed. Reopen it.".into());
                                }
                            }
                            notice = "Tracker saved.".into();
                            reset = true
                        } else {
                            let i = match a {
                                Complete(i) | Toggle(i, _) | Adjust(i, _) => i,
                                _ => unreachable!(),
                            };
                            index = Some(i);
                            t = list.get(i).ok_or("Tracker unavailable.")?.clone();
                            match a {
                                Complete(_) => {
                                    if done(&t) {
                                        // Undo a manual completion without resetting earned progress.
                                        let count=rows(&t,"checklist").len();
                                        if count>0 && checked(&t)==count {
                                            toggle(&mut t,count-1)?;
                                        }
                                        let previous=t["nativeBeforeCompletion"].as_i64().unwrap_or(manual(&t));
                                        if linked(&t) && checked(&t) as i64 >= target(&t) {
                                            for m in (0..count).rev() {
                                                if (checked(&t) as i64) < target(&t) {break;}
                                                t["checklist"][m]["completed"]=json!(false);
                                            }
                                        }
                                        let credit=if linked(&t) {checked(&t) as i64} else {0};
                                        t["current"]=json!(previous.clamp(0,target(&t)-1-credit));
                                        t["nativeBeforeCompletion"]=Value::Null;
                                        milestone_cue=Some(crate::sounds::Cue::Undo);
                                    } else {
                                        t["nativeBeforeCompletion"]=json!(manual(&t));
                                        let credit=if linked(&t) {checked(&t) as i64} else {0};
                                        t["current"]=json!(target(&t)-credit);
                                    }
                                }
                                Toggle(_, m) => {
                                    t["nativeBeforeCompletion"]=Value::Null;
                                    toggle(&mut t, m)?;
                                    milestone_cue =
                                        Some(if t["checklist"][m]["completed"] == true {
                                            crate::sounds::Cue::Step
                                        } else {
                                            crate::sounds::Cue::Undo
                                        });
                                }
                                Adjust(_, delta) => {
                                    t["nativeBeforeCompletion"]=Value::Null;
                                    t["current"] = json!(manual(&t).saturating_add(delta).max(0))
                                }
                                _ => {}
                            }
                        }
                        let before = index.is_some_and(|i| done(&list[i]));
                        if sync(&mut t, before, &date) {
                            celebration = true;
                            notice = format!("Completed   ·   {}", val(&t, "title"))
                        } else if before && !done(&t) {
                            notice = "Tracker reopened.".into()
                        }
                        let complete = done(&t);
                        if let Some(i) = index {
                            list[i] = t
                        } else {
                            list.insert(0, t)
                        }
                        if reset {
                            notice = if complete && !celebration {
                                "Saved in Completed.".into()
                            } else {
                                notice
                            }
                        }
                    }
                }
                app.store.commit(&mut app.reference, next)?;
                if reset {
                    let saved_index = self.index.unwrap_or(0);
                    self.filters = json!({"status":if done(&app.reference.data["achievements"][saved_index]){"Completed"}else{"Active"}})
                }
                self.close();
                app.store.notice = notice;
                if celebration {
                    let d = &app.reference.data;
                    if crate::appearance::intensity(&d["settings"]) > 0 {
                        self.celebration = Some(Instant::now())
                    }
                    crate::sounds::notify(d, crate::sounds::Cue::Achievement);
                } else if let Some(cue) = milestone_cue {
                    crate::sounds::notify(&app.reference.data, cue)
                }
                if !reset && !matches!(a, Confirm) && !celebration {
                    return Ok(Task::none());
                }
            }
        }
        Ok(top())
    }
}
impl App {
    pub fn achievement_update(&mut self, a: Action) -> Task<Msg> {
        let session=self.page==0 && matches!(a,Action::Complete(_)|Action::Adjust(..));
        if (self.page != 10 && !session) || !self.store.native {
            return Task::none();
        }
        let mut state = std::mem::take(&mut self.achievements);
        let task = state.act(self, a).unwrap_or_else(|e| {
            state.error = e;
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        });
        if session && !state.error.is_empty(){self.store.notice=state.error.clone()}
        self.achievements = state;
        task
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};
    fn fresh() -> (App, PathBuf) {
        let mut a = App::default();
        a.setup = None;
        let dir = crate::test_support::temp_dir("ach");
        a.store = crate::store::Store::open(dir.join("workspace-v1.json"), &mut a.reference);
        let data = json!({"schemaVersion":1,"characters":[{"id":"one","name":"Test Adventurer"}],"items":[],"settings":{"timeZone":"America/New_York"},"achievements":[
 {"id":"a","title":"Complete the Frostvault set","type":"Gear Collection","scope":"character","character":"Test Adventurer","priority":"High","category":"Dungeons & Trials","current":2,"target":4,"progressMode":"linked","checklist":[{"id":"m1","title":"Ice staff","completed":true,"legacy":1},{"id":"m2","title":"Necklace","completed":false}],"extra":"keep","notes":"Check the final boss chest."},
 {"id":"b","title":"Collect the remaining motif chapters","type":"Motif Collection","scope":"account","priority":"Normal","current":5,"target":14,"category":"Crafting","progressMode":"independent","checklist":[]},
 {"id":"c","title":"Explore Murkmire","type":"Zone Completion","category":"Exploration","scope":"account","priority":"Normal","current":1,"target":1,"completed":true,"completedAt":"2026-10-01"}]});
        a.store.start(&mut a.reference, data).unwrap();
        let _ = a.update(Msg::Page(10));
        (a, dir)
    }
    fn send(app: &mut App, actions: impl IntoIterator<Item = Action>) {
        for a in actions {
            let _ = app.update(Msg::Achievement(a));
        }
    }
    fn set(k: &'static str, x: &str) -> Action {
        Set(k, x.into())
    }
    #[test]
    fn near_boundary() {
        let t = json!({"current":0,"target":100,"checklist":[{"completed":true},{"completed":true},{}]});
        assert!(nearly_done(&t));
        assert_eq!(percent(&t), 67.);
        for (n, d, want) in [
            (66, 100, false),
            (2, 3, true),
            (99, 100, true),
            (100, 100, false),
            (1, 2, false),
        ] {
            assert_eq!(nearly_done(&json!({"current":n,"target":d})), want);
        }
        assert_eq!(percent(&json!({"current":999,"target":1000})), 99.);
    }
    #[test]
    fn independent_and_linked() {
        let mut t =
            json!({"current":3,"target":4,"checklist":[{"completed":true},{"completed":false}]});
        assert_eq!(percent(&t), 75.);
        assert!(!done(&t));
        t["progressMode"] = json!("linked");
        assert_eq!(percent(&t), 100.);
        assert!(done(&t));
        t["current"] = json!(0);
        assert_eq!(percent(&t), 25.);
        toggle(&mut t, 1).unwrap();
        assert!(sync(&mut t, false, "2026-12-17"));
        assert_eq!(t["completedAt"], "2026-12-17");
        assert!(!sync(&mut t, true, "2026-12-18"));
        assert_eq!(t["completedAt"], "2026-12-17");
        toggle(&mut t, 0).unwrap();
        assert!(!sync(&mut t, true, "2026-12-18"));
        assert_eq!(t["completedAt"], "");
    }
    #[test]
    fn lifecycle() {
        let (mut a, dir) = fresh();
        send(&mut a, [Edit(None), Save]);
        assert!(a.achievements.editing());
        assert!(!a.achievements.error.is_empty());
        send(
            &mut a,
            [
                set("title", "Trial tracker"),
                set("scope", "character"),
                set("character", "Test Adventurer"),
                set("target", "2"),
                set("progressMode", "linked"),
                Add,
                Title(0, "Boss one".into()),
                Add,
                Title(1, "Boss two".into()),
                Check(0),
                Shift(0, 1),
                Save,
            ],
        );
        let t = &a.reference.data["achievements"][0];
        assert_eq!(t["characterId"], "one");
        assert_eq!(t["checklist"][1]["title"], "Boss one");
        assert_eq!(current(t), 1);
        assert!(!done(t));
        send(&mut a, [Complete(0)]);
        assert!(done(&a.reference.data["achievements"][0]));
        send(&mut a, [Complete(0)]);
        assert_eq!(current(&a.reference.data["achievements"][0]),1);
        assert_eq!(checked(&a.reference.data["achievements"][0]),1);
        send(&mut a, [Toggle(0, 0)]);
        assert!(a.achievements.celebrating());
        assert!(done(&a.reference.data["achievements"][0]));
        send(&mut a, [Toggle(0, 0)]);
        assert!(!a.achievements.celebrating());
        assert_eq!(
            crate::sounds::take().last(),
            Some(&crate::sounds::Cue::Undo)
        );
        send(&mut a, [Move(0, 1), Delete(1), Cancel]);
        assert_eq!(a.reference.rows("achievements").len(), 4);
        send(&mut a, [Delete(1), Confirm]);
        assert_eq!(a.reference.rows("achievements").len(), 3);
        let mut r = crate::data::Reference {
            data: Value::Null,
            origin: String::new(),
            warning: String::new(),
        };
        let _ = crate::store::Store::open(a.store.path.clone(), &mut r);
        assert_eq!(r.data, a.reference.data);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn filters_and_imported_data() {
        let (mut a, dir) = fresh();
        send(
            &mut a,
            [
                Filter("status", "Nearly done".into()),
                Filter("q", "NECKLACE".into()),
            ],
        );
        let d = &a.reference.data;
        assert!(a.achievements.visible(&d["achievements"][0], d));
        assert!(!a.achievements.visible(&d["achievements"][1], d));
        send(&mut a, [Edit(Some(0)), set("title", "Edited"), Save]);
        let t = &a.reference.data["achievements"][0];
        assert_eq!(t["id"], "a");
        assert_eq!(t["checklist"][0]["legacy"], 1);
        assert_eq!(t["extra"], "keep");
        assert_eq!(t["characterId"], "one");
        send(&mut a, [Edit(Some(2)), Save]);
        assert_eq!(
            a.reference.data["achievements"][2]["completedAt"],
            "2026-10-01"
        );
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn leave_and_write_conflict() {
        let (mut a, dir) = fresh();
        send(&mut a, [Edit(Some(0)), set("title", "Unsaved")]);
        let _ = a.update(Msg::Page(0));
        assert_eq!(a.page, 10);
        send(&mut a, [Keep]);
        let mut d = a.reference.data.clone();
        d["external"] = json!(true);
        fs::write(&a.store.path, d.to_string()).unwrap();
        send(&mut a, [Save]);
        assert!(!a.achievements.error.is_empty());
        assert_eq!(a.achievements.draft["title"], "Unsaved");
        assert_eq!(fs::read_to_string(&a.store.path).unwrap(), d.to_string());
        let _ = a.update(Msg::Page(0));
        send(&mut a, [Discard]);
        assert_eq!(a.page, 0);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn preferences_and_rename() {
        let (mut a, dir) = fresh();
        let mut data = a.reference.data.clone();
        data["settings"]["achievementConfetti"] = json!(false);
        a.store.commit(&mut a.reference, data).unwrap();
        send(&mut a, [Edit(Some(0)), Save, Adjust(0, 1)]);
        assert!(!a.achievements.celebrating());
        assert!(done(&a.reference.data["achievements"][0]));
        let mut form = crate::characters::Form::new(&a.reference.data, Some("one".into())).unwrap();
        form.values[0] = "New name".into();
        let updated = form.apply(&a.reference.data).unwrap();
        assert_eq!(updated["achievements"][0]["character"], "New name");
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn screens() {
        use iced::{Pixels, Rectangle, Renderer, Size};
        let (mut app, dir) = fresh();
        let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
            crate::typography::test_font(),
            Pixels(16.),
        ));
        for (screen, actions) in [
            ("active", vec![]),
            ("editor", vec![Edit(Some(0))]),
            (
                "completed",
                vec![Cancel, Filter("status", "Completed".into()), Adjust(0, 1)],
            ),
            ("delete", vec![Delete(0)]),
        ] {
            send(&mut app, actions);
            for (w, h) in [(900, 660), (1440, 900)] {
                let _ = app.update(Msg::WindowWidth(w as f32));
                let size = Size::new(w as f32, h as f32);
                let vp = iced_graphics::Viewport::with_physical_size(Size::new(w, h), 1.);
                let mut ui = iced_runtime::UserInterface::build(
                    app.view(),
                    size,
                    Default::default(),
                    &mut renderer,
                );
                ui.draw(
                    &mut renderer,
                    &crate::ui::theme(),
                    &iced_core::renderer::Style {
                        text_color: iced::color!(0xebe4d1),
                    },
                    iced_core::mouse::Cursor::Unavailable,
                );
                if let Renderer::Secondary(r) = &mut renderer {
                    let mut pm = tiny_skia::Pixmap::new(w, h).unwrap();
                    r.draw::<String>(
                        &mut pm.as_mut(),
                        &mut tiny_skia::Mask::new(w, h).unwrap(),
                        &vp,
                        &[Rectangle::with_size(size)],
                        iced::color!(0x121510),
                        &[],
                    );
                    assert!(pm.data().chunks_exact(4).any(|p| p[0] > 150));
                    if std::env::var_os("ESO_PREVIEW_PNG").is_some() {
                        for px in pm.data_mut().chunks_exact_mut(4) {
                            px.swap(0, 2)
                        }
                        pm.save_png(format!("achievements-{screen}-{w}.png"))
                            .unwrap()
                    }
                }
            }
        }
        fs::remove_dir_all(dir).unwrap()
    }
}
