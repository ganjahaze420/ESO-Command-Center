// Player edits operate on clones so cancelling a form never touches the workspace.
use crate::{
    companions::{rows, val, SLOTS},
    store::Result,
    App, Msg,
};
use iced::{
    widget::{scrollable, text_editor},
    Task,
};
use serde_json::{json, Value};
use std::collections::HashSet;
pub const TYPES: [&str; 13] = [
    "Axe",
    "Battle Axe",
    "Bow",
    "Dagger",
    "Fire Staff",
    "Frost Staff",
    "Greatsword",
    "Lightning Staff",
    "Mace",
    "Maul",
    "Restoration Staff",
    "Shield",
    "Sword",
];
pub const QUALITY: [&str; 6] = ["Normal", "Fine", "Superior", "Epic", "Legendary", "Mythic"];
pub const STATES: [&str; 3] = ["Experimental", "Tested", "Finalized"];
pub const NOTES: [(&str, &str); 4] = [
    ("priorities", "Combat priorities"),
    ("strengths", "Strengths"),
    ("limitations", "Limitations"),
    ("notes", "Build notes"),
];
pub const TABS: [&str; 5] = ["Overview", "Armor", "Jewelry & weapons", "Skills", "Notes"];
#[derive(Clone, Debug)]
pub enum Action {
    List,
    New,
    View(String),
    Edit(String),
    Tab(usize),
    Change(String, String),
    Note(usize, text_editor::Action),
    Save,
    Cancel,
    Keep,
    Discard,
    Activate(String),
    Duplicate(String),
    Ask(String),
    Delete(String),
    Find(String),
    Role(String),
}
#[derive(PartialEq, Default)]
pub enum Page {
    #[default]
    Library,
    Detail,
    Editor,
    Confirm,
}
#[derive(Default)]
pub struct State {
    pub page: Page,
    pub leave: Option<Box<Msg>>,
    pub tab: usize,
    pub draft: Value,
    pub selected: String,
    pub new: bool,
    pub notes: [text_editor::Content; 4],
    pub search: String,
    pub role: String,
    pub from_detail: bool,
}
pub fn owner<'a>(v: &'a Value, b: &Value) -> Option<&'a Value> {
    rows(v, "characters")
        .iter()
        .find(|c| c["id"] == b["characterId"])
}
pub fn active_id<'a>(v: &'a Value, c: &Value) -> &'a str {
    let mut first = None;
    let mut legacy = None;
    for b in rows(v, "playerBuilds")
        .iter()
        .filter(|b| b["characterId"] == c["id"])
    {
        let id = val(b, "id");
        if id.is_empty() {
            continue;
        }
        if c["activeBuildId"] == id {
            return id;
        }
        if v["activePlayerBuildId"] == id {
            legacy = Some(id)
        }
        first.get_or_insert(id);
    }
    legacy.or(first).unwrap_or("")
}
fn sync(v: &mut Value) {
    let ids = rows(v, "characters")
        .iter()
        .map(|c| active_id(v, c).to_owned())
        .collect::<Vec<_>>();
    for (i, id) in ids.into_iter().enumerate() {
        v["characters"][i]["activeBuildId"] = json!(id)
    }
    v["activePlayerBuildId"] = json!("")
}
fn lookup<'a>(v: &'a Value, id: &str) -> Result<&'a Value> {
    rows(v, "playerBuilds")
        .iter()
        .find(|b| b["id"] == id)
        .ok_or("Build was removed. Return to the library.".into())
}
fn validate(v: &Value) -> Result<()> {
    let mut ids = HashSet::new();
    for b in rows(v, "playerBuilds") {
        let id = val(b, "id");
        if id.trim().is_empty() || !ids.insert(id) {
            return Err("Missing or duplicate player build ID. No changes made.".into());
        }
    }
    Ok(())
}
fn prepare(mut b: Value) -> Result<Value> {
    if b["weapons"].is_null() || b["weapons"] == json!([]) {
        b["weapons"] = json!([{"type":val(&b,"weapon"),"trait":val(&b,"weaponTrait"),"quality":val(&b,"weaponQuality")}])
    }
    for (key, count) in [("armor", 10), ("weapons", 2), ("skills", 12)] {
        if b[key].is_null() {
            b[key] = json!([])
        }
        let entries = b[key]
            .as_array_mut()
            .ok_or(format!("Invalid {key} format."))?;
        while entries.len() < count {
            entries.push(Value::Null)
        }
        for (i, e) in entries.iter_mut().take(count).enumerate() {
            if key == "skills" {
                if e.is_null() {
                    *e = json!("")
                }
                if !e.is_string() {
                    return Err("Unsupported skill format.".into());
                }
                continue;
            }
            if e.is_null() {
                *e = json!({})
            }
            if !e.is_object() {
                return Err(format!("Invalid {key} slot."));
            }
            if val(e, "slot").is_empty() {
                e["slot"] = if key == "armor" {
                    json!(SLOTS[i])
                } else {
                    json!(format!("Weapon {}", i + 1))
                }
            }
            if key == "weapons" && e["type"].is_null() {
                e["type"] = json!(val(e, "weapon"))
            }
            if key == "weapons" {
                if e["offHand"].is_null() {
                    e["offHand"] = json!({});
                }
                if !e["offHand"].is_object() {
                    return Err("Invalid off-hand data".into());
                }
                for k in ["type", "trait", "quality", "enchantment", "set"] {
                    if e["offHand"][k].is_null() {
                        e["offHand"][k] = json!("");
                    }
                }
            }
            for field in [
                "set",
                "quality",
                "trait",
                "enchantment",
                if key == "armor" { "weight" } else { "type" },
            ] {
                if e[field].is_null() {
                    e[field] = json!("")
                }
            }
        }
    }
    for key in [
        "name",
        "role",
        "className",
        "characterId",
        "sets",
        "priorities",
        "notes",
        "limitations",
        "strengths",
    ] {
        if b[key].is_null() {
            b[key] = json!("")
        }
    }
    if b["status"].is_null() {
        b["status"] = json!("Experimental")
    }
    Ok(b)
}
pub fn sets(b: &Value) -> String {
    let mut unique = vec![];
    for slot in rows(b, "armor").iter().chain(rows(b, "weapons")) {
        for item in [slot, &slot["offHand"]] {
            let set = val(item, "set").trim();
            if !set.is_empty() && !unique.contains(&set) {
                unique.push(set)
            }
        }
    }
    if unique.is_empty() {
        val(b, "sets").to_string()
    } else {
        unique.join("  ·  ")
    }
}
pub fn linked(t: &Value, player: bool, id: &str) -> bool {
    let keys: &[&str] = if player {
        &[
            "/playerBuildId",
            "/buildId",
            "/playerBuildSnapshot/id",
            "/buildSnapshot/id",
        ]
    } else {
        &["/playerBuildId", "/playerBuildSnapshot/id"]
    };
    !id.is_empty()
        && keys
            .iter()
            .any(|k| t.pointer(k).and_then(Value::as_str) == Some(id))
}
pub fn impact(v: &Value, id: &str) -> (usize, usize, usize) {
    let mut tests = 0;
    let mut files = 0;
    for t in rows(v, "playerTests")
        .iter()
        .filter(|t| linked(t, true, id))
    {
        tests += 1;
        files += rows(t, "attachments").len()
    }
    (
        tests,
        files,
        rows(v, "companionTests")
            .iter()
            .filter(|t| linked(t, false, id))
            .count(),
    )
}
fn remove(v: &mut Value, id: &str) -> Result<()> {
    lookup(v, id)?;
    v["playerBuilds"]
        .as_array_mut()
        .unwrap()
        .retain(|b| b["id"] != id);
    if let Some(tests) = v["playerTests"].as_array_mut() {
        tests.retain(|t| !linked(t, true, id))
    }
    if let Some(tests) = v["companionTests"].as_array_mut() {
        for t in tests.iter_mut().filter(|t| linked(t, false, id)) {
            t["playerBuildId"] = json!("");
            t["playerBuildSnapshot"] = Value::Null;
        }
    }
    Ok(())
}
fn new_id() -> String {
    format!(
        "player_build_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}
impl State {
    fn open(&mut self, b: Value, page: Page, new: bool) -> Result<()> {
        let draft = prepare(b)?;
        self.from_detail = self.page == Page::Detail && !new;
        self.selected = val(&draft, "id").to_string();
        self.new = new;
        self.tab = 0;
        self.notes = NOTES.map(|(k, _)| text_editor::Content::with_text(val(&draft, k)));
        self.draft = draft;
        self.page = page;
        Ok(())
    }
    fn close(&mut self) {
        self.page = Page::Library;
        self.draft = Value::Null;
        self.selected.clear();
        self.notes = Default::default();
        self.new = false;
        self.from_detail = false;
    }
}
impl App {
    pub fn player_update(&mut self, a: Action) -> Task<Msg> {
        use Action::*;
        let jump = !matches!(a, Change(..) | Note(..) | Find(_) | Role(_));
        self.store.notice.clear();
        if let Err(e) = self.player_action(a) {
            self.store.notice = e
        }
        if jump || !self.store.notice.is_empty() {
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        } else {
            Task::none()
        }
    }
    fn player_action(&mut self, a: Action) -> Result<()> {
        use Action::*;
        if !self.store.native {
            return Err("Read-only preview.".into());
        }
        let v = &self.reference.data;
        let state = &mut self.player;
        match a {
            Find(q) => {
                state.search = q;
                return Ok(());
            }
            Role(r) => {
                state.role = r;
                return Ok(());
            }
            List => {
                state.close();
                return Ok(());
            }
            Cancel => {
                if state.from_detail {
                    let b = lookup(v, &state.selected)?.clone();
                    return state.open(b, Page::Detail, false);
                }
                state.close();
                return Ok(());
            }
            Tab(i) if i < TABS.len() => {
                state.tab = i;
                return Ok(());
            }
            Change(path, value) if state.page == Page::Editor => {
                *state.draft.pointer_mut(&path).ok_or("Unknown field")? = json!(value);
                return Ok(());
            }
            Note(i, event) if state.page == Page::Editor && i < 4 => {
                let content = &mut state.notes[i];
                let edit = event.is_edit();
                content.perform(event);
                if edit {
                    state.draft[NOTES[i].0] = json!(content
                        .lines()
                        .map(|s| s.to_string())
                        .collect::<Vec<_>>()
                        .join("\n"))
                }
                return Ok(());
            }
            _ => (),
        }
        validate(v)?;
        match &a {
            New => return state.open(json!({"id":new_id()}), Page::Editor, true),
            Edit(id) | View(id) | Ask(id) => {
                let b = lookup(v, id)?.clone();
                let page = match a {
                    Edit(_) => Page::Editor,
                    View(_) => Page::Detail,
                    _ => Page::Confirm,
                };
                return state.open(b, page, false);
            }
            _ => (),
        }
        let mut next = v.clone();
        if next["playerBuilds"].is_null() {
            next["playerBuilds"] = json!([])
        }
        sync(&mut next);
        let stamp = || json!(chrono::Utc::now().to_rfc3339());
        let mut detail = None;
        let msg = match a.clone() {
            Save if state.page == Page::Editor => {
                let mut b = state.draft.clone();
                for w in b["weapons"].as_array_mut().ok_or("Invalid weapon slots")? {
                    if !crate::companions::ONE_HAND.contains(&val(w, "type"))
                        || !crate::companions::ONE_HAND.contains(&val(&w["offHand"], "type"))
                    {
                        if let Some(m) = w.as_object_mut() {
                            m.remove("offHand");
                        }
                    }
                }
                let name = val(&b, "name").trim().to_owned();
                if name.is_empty() {
                    state.tab = 0;
                    return Err("Enter a build name before saving.".into());
                }
                b["name"] = json!(name);
                b["updatedAt"] = stamp();
                if !val(&b, "characterId").is_empty() && owner(v, &b).is_none() {
                    state.tab = 0;
                    return Err("Choose an existing character or Unassigned.".into());
                }
                if b.get("characterName").is_some() {
                    b["characterName"] = json!(owner(v, &b).map(|c| val(c, "name")).unwrap_or(""))
                }
                let builds = next["playerBuilds"]
                    .as_array_mut()
                    .ok_or("Missing player build list.")?;
                if state.new {
                    builds.push(b)
                } else {
                    let old = builds
                        .iter_mut()
                        .find(|x| x["id"] == state.selected)
                        .ok_or("This build no longer exists.")?;
                    *old = b;
                }
                detail = Some(state.selected.clone());
                "Build saved."
            }
            Duplicate(id) => {
                let mut copy = lookup(v, &id)?.clone();
                let key = new_id();
                copy["id"] = json!(key);
                copy["name"] = json!(format!("{} (Copy)", val(&copy, "name")));
                copy["status"] = json!("Experimental");
                copy["updatedAt"] = stamp();
                next["playerBuilds"]
                    .as_array_mut()
                    .ok_or("Missing builds")?
                    .push(copy);
                detail = Some(key);
                "Experimental copy created. The original and its tests are unchanged."
            }
            Activate(id) => {
                let b = lookup(v, &id)?;
                let c = next["characters"]
                    .as_array_mut()
                    .ok_or("Missing characters")?
                    .iter_mut()
                    .find(|c| c["id"] == b["characterId"])
                    .ok_or("Assign a character before activating this build.")?;
                c["activeBuildId"] = json!(id);
                if state.page == Page::Detail {
                    detail = Some(id)
                }
                "Active build updated."
            }
            Delete(id) if state.page == Page::Confirm && state.selected == id => {
                remove(&mut next, &id)?;
                crate::recovery::HELP
            }
            _ => return Err("No changes made.".into()),
        };
        if matches!(a, Save) && !state.new {
            let old=lookup(v,&state.selected)?;
            let new=lookup(&next,&state.selected)?.clone();
            crate::versions::remember(&mut next,"",old,&new)?;
        }
        crate::versions::forget_removed(&mut next);
        sync(&mut next);
        if let Delete(ref id)=a{
            let index=rows(v,"playerBuilds").iter().position(|b|b["id"]==id.as_str()).ok_or("Missing build.")?;
            crate::recovery::group(v,&mut next,"playerBuilds","",index)?;
        }
        validate(&next)?;
        self.store.commit(&mut self.reference, next)?;
        state.close();
        if let Some(id) = detail {
            state.open(
                lookup(&self.reference.data, &id)?.clone(),
                Page::Detail,
                false,
            )?
        }
        self.store.notice = msg.into();
        Ok(())
    }
}
