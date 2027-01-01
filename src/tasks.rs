use crate::{
    companions::{rows, val},
    cycles,
    store::Result,
    App, Msg,
};
use chrono::{DateTime, Utc};
use iced::{widget::scrollable, Task};
use serde_json::{json, Value};
pub const TYPES: [&str; 3] = ["daily", "weekly", "goal"];
pub const CATEGORIES: [&str; 14] = [
    "General",
    "Crafting",
    "PvE",
    "PvP",
    "Economy",
    "Guild/Housing",
    "Builds",
    "Gear & Sets",
    "Dungeons & Trials",
    "Collections",
    "Exploration",
    "Companions",
    "Achievements",
    "Custom",
];
#[derive(Debug, Clone)]
pub enum Action {
    GoldManage(bool),
    GoldTab(bool),
    GoldArchive(String,bool),
    GoldCollapse,
    GoldFeature(String),
    Search(String),
    ToggleSteps(String),
    ToggleDashboardSteps(String),
    Widget(String, bool),
    WidgetSize(String, u64),
    WidgetMove(String, i32),
    DashboardCustomize,
    DashboardRows(bool),
    DashboardResetRequest,
    DashboardResetCancel,
    DashboardResetConfirm,
    Status(String),
    Character(String),
    Archive(bool),
    Edit(Option<String>),
    Cancel,
    Set(String, String),
    Flag(String, bool),
    AddPart,
    DropPart(usize),
    Shift(usize, usize),
    Save,
    Done(String),
    Pin(String),
    Sub(String, usize),
    Adjust(String, i64),
    Move(String, String),
    Ask(String),
    Delete(String),
    Reset(usize),
    Confirm(usize),
}
#[derive(Default)]
pub struct State {
    pub managing_gold: bool,
    pub archived_gold: bool,
    pub q: String,
    pub collapsed: std::collections::HashSet<String>,
    pub hide_checklist: bool,
    pub status: String,
    pub who: String,
    pub archive: bool,
    pub draft: Option<Value>,
    pub original: Option<Value>,
    pub leave: Option<Box<Msg>>,
    pub deleting: Option<String>,
    pub reset: Option<usize>,
}
fn id() -> String {
    format!(
        "item_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}
pub fn num(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_f64().map(|n| n as i64))
        .or_else(|| v.as_str()?.parse().ok())
        .unwrap_or(0)
}
pub fn economy(t: &Value) -> bool {
    t["type"] == "goal" && t["category"] == "Economy"
}
pub fn metric(t: &Value) -> &str {
    match val(t, "economyMetric") {
        "bank" => "bank",
        "netProfit" => "netProfit",
        "" if t["id"] == "g6" => "bank",
        _ => "total",
    }
}
pub fn amount(data: &Value, t: &Value) -> Option<i64> {
    if !economy(t) {
        return Some(num(&t["current"]));
    }
    gold_amount(crate::economy::balances(data),t)
}
pub fn gold_amount(b: crate::economy::Balance,t:&Value)->Option<i64>{
    let n = match metric(t) {
        "bank" => b.bank,
        "netProfit" => b.net(),
        _ => b.total()?,
    };
    Some(n.clamp(i64::MIN as i128, i64::MAX as i128) as i64)
}
pub fn increment(t: &Value) -> i64 {
    match total(t) {
        1_000_000.. => 10000,
        10000.. => 1000,
        1000.. => 100,
        _ => 1,
    }
}
fn credit(t: &Value) -> i64 {
    rows(t, "subtasks")
        .iter()
        .filter(|p| p["completed"] == true)
        .fold(0i64, |n, p| {
            n.saturating_add(num(&p["contribution"]).max(0))
        })
}
pub fn total(t: &Value) -> i64 {
    num(&t["target"]).max(1)
}
pub fn completed(data: &Value, t: &Value) -> bool {
    t["completed"] == true || economy(t) && amount(data, t).is_some_and(|x| x >= total(t))
}
pub fn percent(data: &Value, t: &Value) -> f32 {
    if completed(data, t) {
        return 100.;
    }
    let subs = rows(t, "subtasks");
    let numeric = t["useNumeric"] == true || economy(t);
    let p = if numeric {
        (100. * amount(data, t).unwrap_or(0) as f32 / total(t) as f32).clamp(0., 100.)
    } else {
        0.
    };
    if subs.is_empty() || economy(t) {
        return p;
    }
    let q =
        100. * subs.iter().filter(|s| s["completed"] == true).count() as f32 / subs.len() as f32;
    if numeric {
        p.min(q)
    } else {
        q
    }
}
pub fn matches_character(t: &Value, who: &str) -> bool {
    who.is_empty() || val(t, "characterId").is_empty() || t["characterId"] == who
}
#[cfg(test)]
pub fn pinned(t: &Value, who: &str) -> bool {
    cycles::KINDS.contains(&val(t, "type"))
        && !economy(t)
        && t["pinned"] == true
        && t["completed"] != true
        && matches_character(t, who)
}
fn sync(t: &mut Value) {
    if economy(t) {
        return;
    }
    let subs = rows(t, "subtasks");
    let all = subs.iter().all(|x| x["completed"] == true);
    if t["useNumeric"] == true {
        t["completed"] = json!(all && num(&t["current"]) >= total(t))
    } else if !subs.is_empty() {
        t["completed"] = json!(all)
    }
}
fn toggle_sub(t: &mut Value, i: usize) -> Result<()> {
    let sub = rows(t, "subtasks")
        .get(i)
        .filter(|s| s.is_object())
        .ok_or("Missing step.")?;
    let enable = sub["completed"] != true;
    let contribution = num(&sub["contribution"]).max(0);
    t["subtasks"][i]["completed"] = json!(enable);
    if !economy(t) && t["useNumeric"] == true && contribution > 0 {
        let current = num(&t["current"]);
        t["current"] = json!(current
            .saturating_add(if enable { contribution } else { -contribution })
            .max(0))
    }
    sync(t);
    Ok(())
}
fn find(v: &Value, key: &str) -> Result<usize> {
    let mut it = rows(v, "items")
        .iter()
        .enumerate()
        .filter(|(_, t)| t["id"] == key);
    let (i, _) = it.next().ok_or("Entry no longer exists.")?;
    if key.is_empty() || it.next().is_some() {
        return Err("Cannot edit an ambiguous task ID.".into());
    }
    Ok(i)
}
pub(crate) fn draft(mut t: Value) -> Result<Value> {
    if t["subtasks"].is_null() {
        t["subtasks"] = json!([])
    }
    if !t["subtasks"].is_array() || rows(&t, "subtasks").iter().any(|s| !s.is_object()) {
        return Err("Cannot edit malformed steps.".into());
    }
    t["current"] = json!(num(&t["current"]).to_string());
    t["target"] = json!(total(&t).to_string());
    for sub in t["subtasks"].as_array_mut().unwrap() {
        sub["contribution"] = json!(num(&sub["contribution"]).to_string())
    }
    Ok(t)
}
fn number(v: &Value) -> Result<i64> {
    v.as_str()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .filter(|n| *n >= 0)
        .ok_or("Enter a whole number of zero or more.".into())
}
fn finish(data: &Value, mut t: Value) -> Result<Value> {
    let title = val(&t, "title").trim().to_string();
    if title.is_empty() {
        return Err("Enter a title.".into());
    }
    t["title"] = json!(title);
    let eco = economy(&t);
    let numeric = eco || t["useNumeric"] == true;
    if eco {
        t["unit"] = json!("gold");
        t["economyMetric"] = json!(metric(&t));
    } else {
        t["economyMetric"] = json!("")
    }
    t["useNumeric"] = json!(numeric);
    t["target"] = json!(if numeric { number(&t["target"])? } else { 1 });
    if num(&t["target"]) < 1 {
        return Err("Target must be at least 1.".into());
    }
    t["current"] = json!(if numeric { number(&t["current"])? } else { 0 });

    let who = val(&t, "characterId");
    let name = if who.is_empty() {
        ""
    } else {
        val(
            rows(data, "characters")
                .iter()
                .find(|c| c["id"] == who)
                .ok_or("Choose an existing character or All characters.")?,
            "name",
        )
    };
    t["characterName"] = json!(name);
    for sub in t["subtasks"].as_array_mut().unwrap() {
        if val(sub, "title").trim().is_empty() {
            return Err("Name or remove each empty step.".into());
        }
        let value = if numeric && !eco {
            number(&sub["contribution"])?
        } else {
            0
        };
        sub["contribution"] = json!(value);
    }
    sync(&mut t);
    Ok(t)
}
impl App {
    pub fn cycle_check(&mut self, now: DateTime<Utc>, baseline: bool) -> Result<()> {
        if !self.store.native || self.store.blocked {
            return Ok(());
        }
        if let Some((next, fired)) = cycles::advance(&self.reference.data, now, baseline)? {
            let changed = fired.iter().any(|b| *b);
            self.store
                .write_workspace(&mut self.reference, next, changed)?;
            if changed {
                if fired[0] {
                    if let Some((_,original,draft))=&mut self.routines.draft {
                        for step in original.activities.iter_mut().chain(draft.activities.iter_mut()) {step.done=false;}
                    }
                }
                // Apply cycle resets to both versions so a reset alone is not a user edit.
                for d in [&mut self.tasks.draft, &mut self.tasks.original]
                    .into_iter()
                    .flatten()
                {
                    if !d["id"].is_null()
                        && (0..2).any(|i| fired[i] && d["type"] == cycles::KINDS[i])
                    {
                        cycles::clear(d);
                        d["current"] = json!("0")
                    }
                }
                self.removal = None;
                self.store.notice = match fired {
                    [true, true] => "Daily and weekly tasks reset.",
                    [true, false] => "Daily tasks reset.",
                    _ => "Weekly tasks reset.",
                }
                .into()
            }
        }
        Ok(())
    }
    pub fn task_update(&mut self, action: Action) -> Task<Msg> {
        use Action::*;
        let mut snap = matches!(
            action,
            Edit(_) | Save | Ask(_) | Cancel | Archive(_) | Delete(_) | Confirm(_)
        );
        self.store.notice.clear();
        if let Err(e) = self.task_action(action) {
            self.store.notice = e;
            snap = true
        }
        if snap {
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        } else {
            Task::none()
        }
    }
    fn task_action(&mut self, a: Action) -> Result<()> {
        use Action::*;
        if !self.store.native {
            return Err("Read-only preview.".into());
        }
        let data = &self.reference.data;
        let st = &mut self.tasks;
        let dashboard_steps = matches!(a, ToggleDashboardSteps(_));
        match a {
            ToggleSteps(id) | ToggleDashboardSteps(id) => {
                let key = if dashboard_steps {
                    "nativeCollapsedDashboardTasks"
                } else {
                    "nativeCollapsedTasks"
                };
                let mut next = data.clone();
                let mut ids = next["settings"][key]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                if ids.iter().any(|v| v == &json!(id)) {
                    ids.retain(|v| v != &json!(id));
                } else {
                    ids.push(json!(id));
                }
                next["settings"][key] = json!(ids);
                return self.store.write_workspace(&mut self.reference, next, false);
            }
            DashboardRows(enabled) => {
                let mut next = data.clone();
                next["settings"]["freeDashboard"]=json!(false);
                next["settings"]["nativeDashboardRows"] = json!(enabled);
                return self.store.write_workspace(&mut self.reference, next, false);
            }
            DashboardCustomize => {
                self.scenery.drag=None;
                self.scenery.reset=false;
                self.scenery.list=false;
                self.dashboard_customizing = !self.dashboard_customizing;
                self.dashboard_reset_pending = false;
                return Ok(());
            }
            DashboardResetRequest => {
                self.dashboard_reset_pending = true;
                return Ok(());
            }
            DashboardResetCancel => {
                self.dashboard_reset_pending = false;
                return Ok(());
            }
            DashboardResetConfirm => {
                if !self.dashboard_reset_pending {
                    return Ok(());
                }
                self.dashboard_reset_pending = false;
                let mut next = data.clone();
                next["settings"]["nativeWidgets"] = json!({});
                next["settings"]["nativeLayoutReset"] = json!(true);
                next["settings"]["nativeDashboardRows"] = json!(true);
                next["settings"]["nativeHideChecklist"] = json!(false);
                next["settings"]["nativeWidgetSizes"] = json!({});
                next["settings"]["nativeWidgetOrder"] = json!([]);
                return self.store.write_workspace(&mut self.reference, next, false);
            }
            WidgetSize(key, size) => {
                if !crate::dashboard::valid(&key) {
                    return Err("Unknown widget".into());
                }
                let mut next = data.clone();
                next["settings"]["nativeWidgetSizes"][key] = json!(size.clamp(1, 4));
                return self.store.write_workspace(&mut self.reference, next, false);
            }
            WidgetMove(key, direction) => {
                let mut order = crate::dashboard::order(&data["settings"]);
                if let Some(i) = order.iter().position(|v| v == &key) {
                    let target = i as i32 + direction;
                    if target >= 0 && target < order.len() as i32 {
                        order.swap(i, target as usize);
                    }
                }
                let mut next = data.clone();
                next["settings"]["nativeWidgetOrder"] = json!(order);
                return self.store.write_workspace(&mut self.reference, next, false);
            }
            Widget(key, visible) => {
                if !crate::dashboard::valid(&key) {
                    return Err("Unknown widget".into());
                }
                let mut next = data.clone();
                next["settings"]["nativeWidgets"][key] = json!(visible);
                return self.store.write_workspace(&mut self.reference, next, false);
            }
            Search(q) => {
                st.q = q;
                return Ok(());
            }
            Character(s) => {
                let mut next = data.clone();
                next["settings"]["nativeTaskCharacter"] = json!(s);
                self.store
                    .write_workspace(&mut self.reference, next, false)?;
                st.who = s;
                return Ok(());
            }
            Status(s) => {
                let mut next = data.clone();
                next["settings"]["nativeTaskFilters"][self.page.to_string()] = json!(s);
                self.store
                    .write_workspace(&mut self.reference, next, false)?;
                st.status = s;
                return Ok(());
            }
            Archive(v) => {
                let mut next = data.clone();
                next["settings"]["nativeTaskFilters"]["4"] = json!(v);
                self.store
                    .write_workspace(&mut self.reference, next, false)?;
                st.archive = v;
                st.status.clear();
                return Ok(());
            }
            Reset(i) if i < 2 => {
                st.reset = Some(i);
                self.confirm_restore = false;
                return Ok(());
            }
            Cancel => {
                st.reset = None;
                st.deleting = None;
                st.draft = None;
                st.original = None;
                st.leave = None;
                return Ok(());
            }
            GoldManage(on) => {
                st.managing_gold=on;
                st.archived_gold=false;
                return Ok(())
            }
            GoldTab(archived) => {
                st.archived_gold=archived;
                return Ok(());
            }
            GoldArchive(key,archived) => {
                let i=find(data,&key)?;
                let goal=&data["items"][i];
                if self.page!=11 || !economy(goal) {return Err("Choose a gold goal in Economy.".into())}
                let mut next=data.clone();
                next["items"][i]["archived"]=json!(archived);
                self.store.commit(&mut self.reference,next)?;
                self.store.notice=if archived {"Goal moved to Archived."} else {"Goal restored to Active."}.into();
                return Ok(());
            }
            GoldCollapse | GoldFeature(_) => {
                let mut next=data.clone();
                match a {
                    GoldCollapse=>{
                        next["settings"]["goldGoalsCollapsed"]=json!(data["settings"]["goldGoalsCollapsed"]!=true);
                        st.managing_gold=false;
                    }
                    GoldFeature(ref key)=>{
                        let i=find(data,key)?;
                        let t=&data["items"][i];
                        if !economy(t) || t["archived"]==true {return Err("Choose an active gold goal.".into())}
                        next["settings"]["featuredGoldGoal"]=json!(key);
                        next["settings"]["goldGoalsCollapsed"]=json!(false);
                    }
                    _=>unreachable!()
                }
                return self.store.commit(&mut self.reference,next);
            }
            Edit(key) => {
                let t = if let Some(k) = key {
                    let record=&data["items"][find(data,&k)?];
                    if economy(record)!=(self.page==11){return Err("Open the goal in its own section.".into())}
                    record.clone()
                } else {
                    if self.page==11 {
                        json!({"type":"goal","category":"Economy","economyMetric":"total","title":"","target":1,"current":0,"characterId":st.who,"completed":false,"subtasks":[]})
                    } else if (2..=4).contains(&self.page) {
                    json!({"type":TYPES[self.page-2],"title":"","category":"General","characterId":st.who,"completed":false,"subtasks":[],"current":0,"target":1})
                    } else {return Err("Open a task list first.".into())}
                };
                st.draft = Some(draft(t)?);
                st.original = st.draft.clone();
                return Ok(());
            }
            Ask(k) => {
                let i = find(data, &k)?;
                if economy(&data["items"][i]) != (self.page == 11) {
                    return Err("Delete the goal from its own section.".into());
                }
                st.deleting = Some(k);
                return Ok(());
            }
            Set(..) | Flag(..) | AddPart | DropPart(_) | Shift(..) => {
                let d = st.draft.as_mut().ok_or("Editor closed.")?;
                match a {
                    Set(path, v) => {
                        if path.starts_with('/') {
                            *d.pointer_mut(&path).ok_or("Missing step")? = json!(v)
                        } else {
                            d[path] = json!(v)
                        }
                    }
                    Flag(k, b) => d[k] = json!(b),
                    AddPart => d["subtasks"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"id":id(),"title":"","completed":false,"contribution":"0"})),
                    DropPart(i) => {
                        d["subtasks"].as_array_mut().unwrap().remove(i);
                    }
                    Shift(i, j) => d["subtasks"].as_array_mut().unwrap().swap(i, j),
                    _ => (),
                }
                return Ok(());
            }
            _ => (),
        }
        let mut next = data.clone();
        let mut changed = None;
        let adjusting = matches!(a, Adjust(..));
        match a {
            Save => {
                let mut t = finish(data, st.draft.clone().ok_or("Editor closed.")?)?;
                if economy(&t)!=(self.page==11){return Err("Manage gold goals in Economy.".into())}
                if economy(&t) {
                    next["settings"]["goldGoalsCollapsed"]=json!(false);
                    st.managing_gold=true;
                    st.archived_gold=t["archived"]==true;
                }
                let index = if t["id"].is_null() {
                    t["id"] = json!(id());
                    let list = next["items"].as_array_mut().ok_or("Missing task list.")?;
                    list.push(t);
                    list.len() - 1
                } else {
                    let i = find(data, val(&t, "id"))?;
                    let old = &data["items"][i];
                    if t["useNumeric"] == true && !economy(&t) && t["current"] == old["current"] {
                        t["current"] = json!(num(&t["current"])
                            .saturating_add(credit(&t) - credit(old))
                            .max(0));
                        sync(&mut t);
                    }
                    next["items"][i] = t;
                    i
                };
                changed = Some(index)
            }
            Delete(k) if st.deleting.as_deref() == Some(&k) => {
                let i = find(data, &k)?;
                if economy(&data["items"][i]) != (self.page == 11) {
                    return Err("Delete the goal from its own section.".into());
                }
                if self.page == 11 && data["settings"]["featuredGoldGoal"] == k.as_str() {
                    if let Some(settings) = next["settings"].as_object_mut() {
                        settings.remove("featuredGoldGoal");
                    }
                }
                let removed=next["items"].as_array_mut().unwrap().remove(i);
                crate::recovery::keep(&mut next,"items",i,removed)?;
                for key in ["nativeCollapsedTasks", "nativeCollapsedDashboardTasks"] {
                    if let Some(ids) = next["settings"].get_mut(key).and_then(Value::as_array_mut) {
                        ids.retain(|id| id.as_str() != Some(k.as_str()));
                    }
                }
            }
            Confirm(i) if st.reset == Some(i) && i < 2 => {
                cycles::reset(&mut next, cycles::KINDS[i])
            }
            Move(k, key) => {
                let i = find(data, &k)?;
                let j = find(data, &key)?;
                if data["items"][i]["type"] == data["items"][j]["type"] {
                    next["items"].as_array_mut().unwrap().swap(i, j)
                }
            }
            Done(ref k) | Pin(ref k) | Adjust(ref k, _) | Sub(ref k, _) => {
                let index = find(data, k)?;
                let t = &mut next["items"][index];
                changed = Some(index);
                match a {
                    Done(_) => {
                        let done = !completed(data, t);
                        if economy(t) && !done && amount(data, t).is_some_and(|x| x >= total(t)) {
                            return Err(
                                "Raise the live gold target in Edit to reopen this goal.".into()
                            );
                        }
                        if !done && t["useNumeric"] == true && !economy(t) {
                            let current = num(&t["current"]);
                            t["current"] = json!((current - credit(t)).max(0).min(total(t) - 1));
                        }
                        t["completed"] = json!(done);
                        if done && t["useNumeric"] == true && !economy(t) {
                            t["current"] = json!(num(&t["current"]).max(total(t)))
                        }
                        if let Some(parts) = t["subtasks"].as_array_mut() {
                            for s in parts.iter_mut().filter(|s| s.is_object()) {
                                s["completed"] = json!(done)
                            }
                        }
                    }
                    Pin(_) => t["pinned"] = json!(t["pinned"] != true),
                    Sub(_, i) => toggle_sub(t, i)?,
                    Adjust(_, delta) if !economy(t) => {
                        let step = increment(t);
                        t["current"] =
                            json!(num(&t["current"]).saturating_add(delta * step).max(0));
                        sync(t)
                    }
                    _ => return Err("Invalid task change.".into()),
                }
            }
            _ => return Err("No pending action.".into()),
        }
        // A completion or reopen cue takes precedence over an ordinary counter step.
        let sound = changed.and_then(|i| completion_sound(data, &next, i).or_else(|| {
            use crate::sounds::Cue;
            let item = &next["items"][i];
            if !adjusting || item["type"] != "daily" || item["useNumeric"] != true {
                return None;
            }
            match num(&item["current"]).cmp(&num(&data["items"][i]["current"])) {
                std::cmp::Ordering::Greater => Some(Cue::Step),
                std::cmp::Ordering::Less => Some(Cue::Undo),
                std::cmp::Ordering::Equal => None,
            }
        }));
        let goal = changed
            .filter(|i| {
                next["items"][*i]["type"] == "goal"
                    && completed(data, &data["items"][*i]) != completed(&next, &next["items"][*i])
            })
            .map(|i| completed(&next, &next["items"][i]));
        if self.page!=11 && goal == Some(false) && st.archive {
            next["settings"]["nativeTaskFilters"]["4"] = json!(false);
        }
        self.store.commit(&mut self.reference, next)?;
        if let Some(cue) = sound {
            crate::sounds::notify(&self.reference.data, cue)
        }
        if let Some(done) = goal.filter(|_|self.page!=11) {
            if done {
                self.store.notice = "Goal completed. Find it in Archive.".into()
            } else if st.archive {
                st.archive = false;
                self.store.notice = "Goal reopened.".into()
            }
        }

        st.draft = None;
        st.original = None;
        st.leave = None;
        st.reset = None;
        st.deleting = None;
        Ok(())
    }
}

fn completion_sound(old: &Value, new: &Value, i: usize) -> Option<crate::sounds::Cue> {
    use crate::sounds::Cue;
    if !crate::sounds::enabled(new, Cue::Task) {
        return None;
    }
    let before = &old["items"][i];
    let now = &new["items"][i];
    if before.is_null() {
        return None;
    }
    if completed(old, before) && !completed(new, now) {
        return Some(Cue::Undo);
    }
    if !completed(old, before) && completed(new, now) {
        return Some(if now["type"] == "goal" {
            Cue::Goal
        } else {
            Cue::Task
        });
    }
    if rows(now, "subtasks")
        .iter()
        .enumerate()
        .any(|(j, t)| t["completed"] != true && before["subtasks"][j]["completed"] == true)
    {
        return Some(Cue::Undo);
    }
    if now["subtasks"]
        .as_array()?
        .iter()
        .enumerate()
        .any(|(j, t)| t["completed"] == true && before["subtasks"][j]["completed"] != true)
    {
        return Some(Cue::Step);
    }
    None
}
#[test]
fn sound_only_for_progress() {
    use crate::sounds::Cue;
    let a = json!({"items":[{"type":"daily","completed":false,"subtasks":[{"completed":false}]}]});
    let mut b = a.clone();
    b["items"][0]["subtasks"][0]["completed"] = json!(true);
    assert_eq!(completion_sound(&a, &b, 0), Some(Cue::Step));
    assert_eq!(completion_sound(&b, &a, 0), Some(Cue::Undo));
    b["items"][0]["completed"] = json!(true);
    assert_eq!(completion_sound(&a, &b, 0), Some(Cue::Task));
    assert_eq!(completion_sound(&b, &a, 0), Some(Cue::Undo));
    b["items"][0]["type"] = json!("goal");
    assert_eq!(completion_sound(&a, &b, 0), Some(Cue::Goal));
    b["settings"]["nativeTaskSounds"] = json!(false);
    assert_eq!(completion_sound(&a, &b, 0), None);
    b["settings"]["nativeTaskSounds"] = json!(true);
    b["soundEnabled"] = json!(false);
    assert_eq!(completion_sound(&a, &b, 0), None);
}

#[test]
fn protect_task_and_gold_goal_drafts() {
    use Action::*;
    use Msg::Tracker;
    for page in [2, 3, 4, 11] {
        let mut app = App::default();
        let dir = crate::test_support::temp_dir("task-leave");
        app.setup = None;
        app.store = crate::store::Store::open(dir.join("workspace-v1.json"), &mut app.reference);
        let data = json!({"schemaVersion":1,"characters":[],"items":[],"settings":{}});
        app.store.start(&mut app.reference, data).unwrap();
        let _ = app.update(Msg::Page(page));
        let _ = app.update(Tracker(Edit(None)));
        let _ = app.update(Tracker(Cancel));
        assert!(app.tasks.draft.is_none());
        let _ = app.update(Tracker(Edit(None)));
        let _ = app.update(Tracker(Set("title".into(), "Writs".into())));
        let _ = app.update(Msg::Page(0));
        assert_eq!(app.page, page);
        assert!(app.tasks.leave.is_some());
        let _ = app.update(Msg::KeepTask);
        assert_eq!(app.tasks.draft.as_ref().unwrap()["title"], "Writs");
        let _ = app.update(Tracker(Save));
        assert!(app.tasks.draft.is_none(), "{}", app.store.notice);
        let key = val(&app.reference.data["items"][0], "id").to_owned();
        let _ = app.update(Tracker(Edit(Some(key))));
        let _ = app.update(Tracker(AddPart));
        let _ = app.update(Msg::Close(iced::window::Id::unique()));
        assert!(matches!(app.tasks.leave.as_deref(), Some(Msg::Close(_))));
        let _ = app.update(Msg::KeepTask);
        assert_eq!(rows(app.tasks.draft.as_ref().unwrap(), "subtasks").len(), 1);
        let _ = app.update(Tracker(Cancel));
        assert!(app.tasks.leave.is_some());
        let _ = app.update(Msg::KeepTask);
        let _ = app.update(Msg::Page(0));
        let _ = app.update(Msg::DiscardTask);
        assert_eq!(app.page, 0);
        assert!(app.tasks.draft.is_none());
        assert_eq!(app.reference.data["items"][0]["subtasks"], json!([]));
        let _ = std::fs::remove_dir_all(dir);
    }
}
