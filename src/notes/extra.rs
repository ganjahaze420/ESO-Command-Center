use super::*;
use crate::companions::{rows, val};
use iced::widget::column;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
#[derive(Debug, Clone)]
pub(crate) enum Action {
    Focus,
    WindowFocus,
    Compact,
    Wide,
    SpellToggle,
    SpellPage(usize),
    BeginFocus(iced::window::Id, iced::Size, bool, u64),
    ExitFocus,
    Drop(PathBuf),
    AttachDrop(bool),
    CloseTab(usize),
    Folder(Option<String>),
    Category(Option<String>),
    Destination(String),
    CreateCategory,
    ResetFilters,
    Input(String),
    Move,
    Template,
    Use(String),
    RemoveTemplate(String),
    Fold(usize),
    Jump(usize, usize),
    Expand,
    AddWord(String),
    Forget(String),
    Correct(usize, usize, String),
    Bind(usize, String),
    InsertLink(String, String),
    Follow(String),
    Review(usize),
    Restore(usize),
    Print,
    PrintSelection,
    Printed(String),
}
use Action::*;
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Preferences {
    compact:bool,
    wide:bool,
    hide_spelling:bool,
    words: BTreeSet<String>,
    templates: BTreeMap<String, Doc>,
    keys: BTreeMap<usize, String>,
}
#[derive(Default)]
pub(super) struct State {
    pub(super) tabs: Vec<usize>,
    pub(super) folder: Option<String>,
    pub(super) category: Option<String>,
    pub(super) destination: String,
    pub(super) warning: String,
    pub(super) folds: BTreeSet<usize>,
    pub(super) versions: Vec<Value>,
    pub(super) focus: bool,
    pub(super) restore: Option<(iced::window::Id, iced::Size, bool)>,
    pub(super) generation: u64,
    prefs: Preferences,
    records: Vec<(String, String)>,
    pub(super) input: String,
    review: Option<usize>,
    spell_page:usize,
    pub(super) zone:Option<chrono_tz::Tz>,
    dropped: Vec<PathBuf>,
}
impl State {
    pub(super) fn compact(&self)->bool {self.prefs.compact}
    pub(super) fn wide(&self)->bool {self.prefs.wide}
    pub(super) fn spelling(&self)->Option<&BTreeSet<String>> {
        (!self.prefs.hide_spelling).then_some(&self.prefs.words)
    }
    pub(super) fn now(&self)->chrono::DateTime<chrono_tz::Tz>{
        chrono::Utc::now().with_timezone(&self.zone.unwrap_or(chrono_tz::UTC))
    }
    pub(super) fn remove_tab(&mut self, i: usize) {
        self.tabs.retain(|t| *t != i);
        for t in &mut self.tabs {
            if *t > i {
                *t -= 1
            }
        }
    }
}
pub(super) fn next_versions(v: &Value) -> Vec<Value> {
    rows(v, "nativeNoteVersions").to_vec()
}
pub(super) fn validate(v: &Value) -> Result<(), String> {
    settings(v).map(|_| ())
}
fn settings(v: &Value) -> Result<Preferences, String> {
    let x = &v["nativeNotebook"];
    if x.is_null() {
        return Ok(Default::default());
    }
    if serde_json::to_vec(x).map_err(|e| e.to_string())?.len() > 4 << 20 {
        return Err("Notebook preferences exceed 4 MiB".into());
    }
    let p: Preferences = serde_json::from_value(x.clone()).map_err(|e| e.to_string())?;
    if p.templates.len() > 100
        || p.words.len() > 10000
        || p.templates
            .values()
            .any(|d| d.rows().any(|(_, b)| !b.image.is_empty()))
    {
        return Err("Invalid notebook preferences".into());
    }
    Ok(p)
}
pub(super) const COMMANDS: [(&str, &str); 9] = [
    ("New note", "n"),
    ("Save", "s"),
    ("Find", "f"),
    ("Link", "k"),
    ("Bold", "b"),
    ("Italic", "i"),
    ("Underline", "u"),
    ("Undo", "z"),
    ("Redo", "y"),
];
const KEYS: [&str; 18] = [
    "n", "s", "f", "k", "b", "i", "u", "z", "y", "d", "e", "g", "h", "j", "l", "m", "r", "t",
];
pub(super) fn command(keys: &BTreeMap<usize, String>, k: &str) -> Option<Msg> {
    if !KEYS.contains(&k) {
        return None;
    }
    let i = COMMANDS
        .iter()
        .enumerate()
        .position(|(i, (_, def))| keys.get(&i).map(String::as_str).unwrap_or(def) == k)?;
    Some(match i {
        0 => New,
        1 => Save,
        2 => Tools(1),
        3 => Tools(2),
        4 => Fmt(Format::Bold),
        5 => Fmt(Format::Italic),
        6 => Fmt(Format::Underline),
        7 => Undo,
        _ => Redo,
    })
}
fn records(v: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (key, kind) in [
        ("playerBuilds", "Player build"),
        ("companions", "Companion"),
        ("playerTests", "Player test"),
        ("companionTests", "Companion test"),
        ("achievements", "Achievement"),
    ] {
        for r in rows(v, key) {
            let id = val(r, "id");
            if files::id(id).is_err() {
                continue;
            }
            let name = ["title", "name", "target"]
                .iter()
                .map(|k| val(r, k))
                .find(|s| !s.is_empty())
                .unwrap_or(id);
            out.push((format!("{key}/{id}"), format!("{kind} · {name}")));
            if key == "companions" {
                for b in rows(r, "builds") {
                    if let Ok(bid) = files::id(val(b, "id")) {
                        out.push((
                            format!("companions/{id}/{bid}"),
                            format!("{name} · {}", val(b, "name")),
                        ))
                    }
                }
            }
        }
    }
    out
}
impl crate::App {
    pub(super) fn follow_record(&mut self, key: &str) -> Task<crate::Msg> {
        use crate::Msg as M;
        if self.page != 12
            || self
                .editor
                .as_ref()
                .is_none_or(|e| e.ask != 0 || e.locked || e.focused())
        {
            return Task::none();
        }
        let mut split = key.split('/');
        let kind = split.next().unwrap_or("");
        let id = split.next().unwrap_or("");
        let sub = split.next();
        let data = &self.reference.data;
        let found = rows(data, kind)
            .iter()
            .enumerate()
            .find(|(_, r)| !id.is_empty() && val(r, "id") == id);
        let mut filter = None;
        let target = found.and_then(|(i, r)| {
            Some(match kind {
                "playerBuilds" => (7, M::Player(crate::player::Action::View(id.into())), None),
                "companions" => {
                    let build = if let Some(b) = sub {
                        Some(rows(r, "builds").iter().position(|v| val(v, "id") == b)?)
                    } else {
                        None
                    };
                    (6, M::Companion(crate::companions::Action::Open(i)), build)
                }
                "playerTests" | "companionTests" => (
                    8,
                    M::Journal(crate::journal::Action::Open(kind == "companionTests", i)),
                    None,
                ),
                "achievements" => {
                    filter = Some(val(r, "title").to_owned());
                    (10, M::Achievement(crate::achievements::Action::Clear), None)
                }
                _ => return None,
            })
        });
        let Some((page, action, sub)) = target else {
            if let Some(e) = self.editor.as_mut() {
                e.status = "That record is no longer available.".into()
            }
            return Task::none();
        };
        let mut task = self.update(M::Page(page));
        if self.page != page {
            return task;
        }
        task = task.chain(self.update(action));
        if let Some(j) = sub {
            task = task.chain(self.update(M::Companion(crate::companions::Action::History(j))))
        }
        if let Some(q) = filter {
            self.achievements.filters = json!({"status":"All","q":q})
        }
        task
    }
}
impl Editor {
    pub(crate) fn focused(&self) -> bool {
        self.extra.focus
    }
    pub(super) fn shortcuts(&self) -> &BTreeMap<usize, String> {
        &self.extra.prefs.keys
    }
    pub(super) fn open_tool(&mut self, n: u8) {
        self.extra.input.clear();
        self.extra.warning.clear();
        self.extra.spell_page=0;
        self.extra.destination = if n == 6 {
            self.note().folder.clone()
        } else {
            String::new()
        };
        if n != 16 {
            self.extra.dropped.clear()
        }
        self.extra.review = None;
        if matches!(n, 8 | 11) && self.dirty {
            self.save();
        }
    }
    pub(super) fn open_tab(&mut self) {
        let i = self.book.active;
        self.extra.review = None;
        self.extra.input.clear();
        self.extra.dropped.clear();
        self.extra.tabs.retain(|j| *j < self.book.notes.len());
        if !self.extra.tabs.contains(&i) {
            if self.extra.tabs.len() >= 6 {
                self.extra.tabs.remove(0);
            }
            self.extra.tabs.push(i);
        }
    }
    pub(super) fn load_extras(&mut self, v: &Value) -> Result<(), String> {
        self.extra.zone=Some(crate::economy::timezone(v));
        self.extra.prefs = settings(v)?;
        self.extra.records = records(v);
        self.extra.versions = next_versions(v);
        Ok(())
    }
    pub(super) fn write_extras(&self, v: &mut Value, list: &[Value]) -> Result<(), String> {
        let p = &self.extra.prefs;
        if !v["nativeNotebook"].is_null()
            || !p.templates.is_empty()
            || !p.words.is_empty()
            || p.compact || p.wide || p.hide_spelling
            || !p.keys.is_empty()
        {
            v["nativeNotebook"] = serde_json::to_value(p).map_err(|e| e.to_string())?;
            validate(v)?;
        }
        let mut history = next_versions(v);
        for (n, new) in self.book.notes.iter().zip(list) {
            let old = &n.original;
            if old["id"].is_string()
                && (old["nativeDoc"] != new["nativeDoc"]
                    || old["title"] != new["title"]
                    || old["nativeDraft"] != new["nativeDraft"])
            {
                history.insert(0,json!({"id":old["id"],"time":chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string(),"title":old["title"],"content":old["content"],"nativeDoc":old["nativeDoc"],"nativeDraft":old["nativeDraft"]}));
            }
        }
        let mut size = 0;
        let mut counts = BTreeMap::new();
        history.retain(|h| {
            let count = counts.entry(val(h, "id").to_string()).or_insert(0);
            if *count >= 10 {
                return false;
            }
            let len = serde_json::to_vec(h).map_or(usize::MAX, |b| b.len());
            if len > 4 * 1024 * 1024 - size {
                return false;
            }
            size += len;
            *count += 1;
            true
        });
        if !history.is_empty() || v.get("nativeNoteVersions").is_some() {
            v["nativeNoteVersions"] = Value::Array(history)
        }
        Ok(())
    }
    pub(super) fn extra_action(&mut self, a: Action) -> Task<Msg> {
        if self.preview.is_some() && !matches!(a, ExitFocus | Printed(_)) {
            return Task::none();
        }
        match a {
            Compact=>{self.extra.prefs.compact= !self.extra.prefs.compact; self.change();}
            Wide=>{self.extra.prefs.wide= !self.extra.prefs.wide; self.change();}
            SpellToggle=>{self.extra.prefs.hide_spelling= !self.extra.prefs.hide_spelling; self.change();}
            SpellPage(n)=>self.extra.spell_page=n,
            WindowFocus if !self.extra.focus=>{
                self.extra.focus=true;
                self.tool=0;
                self.refocus+=1;
            }
            Focus if !self.extra.focus && matches!(self.tool,0|5) => {
                self.extra.generation = self.extra.generation.wrapping_add(1);
                let generation = self.extra.generation;
                return iced::window::get_latest().and_then(move |id| {
                    iced::window::get_maximized(id).then(move |maximized| {
                        iced::window::get_size(id)
                            .map(move |size| Extra(BeginFocus(id, size, maximized, generation)))
                    })
                });
            }
            BeginFocus(id, size, maximized, generation)
                if matches!(self.tool,0|5) && generation == self.extra.generation && !self.extra.focus =>
            {
                self.extra.restore = Some((id, size, maximized));
                self.extra.focus = true;
                self.tool = 0;
                self.refocus += 1;
                return iced::window::change_mode(id, iced::window::Mode::Fullscreen);
            }
            ExitFocus => {
                self.extra.generation = self.extra.generation.wrapping_add(1);
                self.extra.focus = false;
                self.refocus += 1;
                if let Some((id, size, maximized)) = self.extra.restore.take() {
                    let restore = if maximized {
                        iced::window::maximize(id, true)
                    } else {
                        iced::window::maximize(id, false).chain(iced::window::resize(id, size))
                    };
                    return iced::window::change_mode(id, iced::window::Mode::Windowed)
                        .chain(restore);
                }
            }
            CloseTab(i) => {
                if self.extra.tabs.len() > 1 {
                    self.extra.tabs.retain(|j| *j != i);
                    if i == self.book.active {
                        return self.update(Select(*self.extra.tabs.last().unwrap()));
                    }
                }
            }
            Drop(path) => {
                if !self.focused() && self.extra.dropped.len() < 32 {
                    self.extra.dropped.push(path);
                    self.tool = 16;
                }
            }
            AttachDrop(inline) => {
                let files = std::mem::take(&mut self.extra.dropped);
                self.tool = 0;
                let mut errors = vec![];
                for path in files {
                    let k = if inline
                        && !self.source
                        && files::extension(&path)
                            .is_ok_and(|x| matches!(x.as_str(), "jpg" | "jpeg" | "webp" | "png"))
                    {
                        1
                    } else {
                        5
                    };
                    if let Err(e) = self.file(k, path) {
                        errors.push(e)
                    }
                }
                if !errors.is_empty() {
                    self.status = errors.join(" · ")
                }
            }
            Folder(s) => self.extra.folder = s,
            Category(s) => self.extra.category = s,
            ResetFilters => {
                self.extra.folder = None;
                self.extra.category = None;
                self.query.clear();
                self.filter = "All notes".into();
            }
            Destination(s) => {
                self.extra.warning.clear();
                self.extra.destination = s;
            }
            Input(s) => {
                self.extra.warning.clear();
                self.extra.input = s
            }
            CreateCategory => {
                let x = self.extra.input.trim().to_owned();
                if x.is_empty() || x.chars().count() > 60 || x.chars().any(char::is_control) {
                    self.extra.warning = "Enter a category name of 1 to 60 characters.".into();
                    return Task::none();
                }
                if self
                    .categories()
                    .iter()
                    .any(|v| v.to_string().eq_ignore_ascii_case(&x))
                    || x.eq_ignore_ascii_case("All categories")
                {
                    self.extra.warning =
                        "This name is already in use. Choose it from the category list.".into();
                    return Task::none();
                }
                self.choose_category(x);
                self.tool = 0;
            }
            Move => {
                let folder = self.destination();
                if self.extra.input.contains(['/', '\\'])
                    || self.extra.input.chars().any(char::is_control)
                {
                    self.extra.warning = "Enter one name. Choose the parent folder above.".into();
                    return Task::none();
                }
                if folder.chars().count() > 140 || folder.split('/').count() > 8 {
                    self.extra.warning = "Use up to eight folder levels and 140 characters.".into();
                    return Task::none();
                }
                if self.note().folder != folder {
                    self.note_mut().folder = folder.clone();
                    if self.extra.folder.is_some() {
                        self.extra.folder = Some(folder);
                    }
                    self.change();
                }
                self.tool = 0
            }
            Template if !self.source => {
                let name = self.extra.input.trim().to_owned();
                if name.is_empty()
                    || name.chars().count() > 80
                    || self.extra.prefs.templates.contains_key(&name)
                {
                    self.status = "Choose a unique name up to 80 characters.".into();
                    return Task::none();
                }
                let mut doc = self.f.doc.clone();
                for a in &mut doc.0 {
                    if let Some(b) = &mut a.end {
                        b.image.clear()
                    }
                }
                self.extra.prefs.templates.insert(name.clone(), doc);
                if self.extra.prefs.templates.len() > 100
                    || serde_json::to_vec(&self.extra.prefs).map_or(true, |b| b.len() > 4 << 20)
                {
                    self.extra.prefs.templates.remove(&name);
                    self.status = "Template storage is full.".into()
                } else {
                    self.extra.input.clear();
                    self.change()
                }
            }
            RemoveTemplate(name) => {
                self.extra.prefs.templates.remove(&name);
                self.change();
            }
            Use(name) => {
                let doc = if let Some(k) = name.strip_prefix("builtin/") {
                    let Some((_,body))=LAYOUTS.iter().find(|(title,_)|*title==k) else{return Task::none()};
                    formats::markdown(&format!("# {k}\n\n{body}"))
                } else if let Some(d) = self
                    .extra
                    .prefs
                    .templates
                    .get(name.strip_prefix("custom/").unwrap_or(""))
                {
                    d.clone()
                } else {
                    return Task::none();
                };
                let _ = self.update(New);
                self.note_mut().title = name.split_once('/').unwrap().1.to_owned();
                self.f = Frame::new(doc);
                self.change();
            }
            Fold(i) => {
                if !self.extra.folds.remove(&i) {
                    self.extra.folds.insert(i);
                }
                self.tool = 0;
                self.f.go(i, false);
                self.rev += 1;
            }
            Expand => {
                self.extra.folds.clear();
                self.rev += 1;
                self.tool = 0;
            }
            Jump(i, end) => {
                self.extra.folds.clear();
                self.f.go(i, false);
                self.f.go(end, true);
                self.tool = if self.tool == 14 { 1 } else { 0 };
                self.rev += 1;
                self.refocus += 1
            }
            AddWord(w) => {
                if self.extra.prefs.words.len() < 10000 && w.len() <= 64 {
                    let w = w.to_lowercase();
                    if !self.extra.prefs.words.insert(w.clone()) {
                        return Task::none();
                    }
                    if serde_json::to_vec(&self.extra.prefs).map_or(true, |b| b.len() > 4 << 20) {
                        self.extra.prefs.words.remove(&w);
                        self.status = "Dictionary storage is full.".into();
                        return Task::none();
                    }
                    self.change()
                }
            }
            Forget(w) => {
                self.extra.prefs.words.remove(&w);
                self.change()
            }
            Correct(i, end, w) => {
                if end <= self.f.doc.len() {
                    self.remember();
                    self.f.go(i, false);
                    self.f.go(end, true);
                    self.f.insert(&w);
                    self.refocus+=1;
                }
            }
            Bind(i, x) => {
                if i < COMMANDS.len() && KEYS.contains(&x.as_str()) {
                    let old = self.key(i).to_owned();
                    if let Some(j) = (0..COMMANDS.len()).find(|j| self.key(*j) == x) {
                        self.extra.prefs.keys.insert(j, old);
                    }
                    self.extra.prefs.keys.insert(i, x);
                    self.change()
                }
            }
            InsertLink(key, title) if !self.source => {
                self.remember();
                if self.f.range().is_empty() {
                    let i = self.f.cursor;
                    self.f.insert(&title);
                    self.f.anchor = i
                }
                self.f.format(Format::Link(format!("ecc:{key}")));
                self.f.go(self.f.range().end, false);
                self.f.style.link.clear();
                self.tool = 0;
            }
            Follow(key) => {
                if let Some(id) = key.strip_prefix("note/") {
                    if let Some(i) = self
                        .book
                        .notes
                        .iter()
                        .position(|n| val(&n.original, "id") == id && !id.is_empty())
                    {
                        self.tool = 0;
                        return self.update(Select(i));
                    }
                    self.status = "Linked note is no longer available.".into();
                }
            }
            Review(i) => self.extra.review = Some(i),
            Restore(i) => {
                if self.dirty {
                    self.status = "Save changes before restoring a version.".into();
                    return Task::none();
                }
                if let Some(v) = self
                    .extra
                    .versions
                    .get(i)
                    .filter(|v| v["id"] == self.note().original["id"])
                {
                    if let Ok(doc) = super::bridge::parse_doc(v) {
                        let title = val(v, "title").to_owned();
                        let source = v["nativeDraft"].as_str().map(String::from);
                        self.sync();
                        let n = self.note_mut();
                        n.title = title;
                        n.doc = doc;
                        n.source = source;
                        self.activate();
                        self.change();
                        self.save();
                    } else {
                        self.status = "Could not read this version.".into()
                    }
                }
            }
            Print | PrintSelection => {
                self.tool = 0;
                return self.print_task(matches!(a, PrintSelection));
            }
            Printed(t) => self.status = t,
            _ => {}
        }
        Task::none()
    }
    pub(super) fn key(&self, i: usize) -> &str {
        self.extra
            .prefs
            .keys
            .get(&i)
            .map(String::as_str)
            .unwrap_or(COMMANDS[i].1)
    }
}
fn action<'a>(label: impl Into<String>, m: Msg) -> crate::keys::KeyButton<'a, Msg> {
    crate::keys::button(crate::typography::button_text(label.into()).size(15))
        .on_press(m)
        .padding([7, 11])
}
const LAYOUTS:[(&str,&str);12]=[
    ("Build planner","## Gear\n\n- [ ] Armor\n- [ ] Weapons\n- [ ] Jewelry\n\n## Skills\n\n## Results"),
    ("Dungeon guide","## Party roles\n\n## Boss mechanics\n\n1. First encounter\n2. Final encounter\n\n## Rewards"),
    ("Farming route","## Starting point\n\n- [ ] Gather materials\n- [ ] Check traders\n\n## Yield"),
    ("Housing project","## House and theme\n\n## Budget\n\n- [ ] Plan rooms\n- [ ] Place lighting\n- [ ] Check furnishing limits"),
    ("Furnishing shopping list","## Item, source and price\n\n- [ ] Furniture\n- [ ] Lighting\n- [ ] Decorations\n\n## Gold remaining"),
    ("Gear collection","## Set and source\n\n- [ ] Head\n- [ ] Shoulders\n- [ ] Chest\n- [ ] Hands\n- [ ] Waist\n- [ ] Legs\n- [ ] Feet\n- [ ] Weapons\n- [ ] Jewelry"),
    ("Tome progression","## Season and deadline\n\n- [ ] Daily challenges\n- [ ] Weekly challenges\n- [ ] Claim rewards"),
    ("Trial strategy","## Group roles\n\n## Boss phases\n\n1. Positioning\n2. Mechanics\n3. Execute\n\n## Review"),
    ("Inventory planning","## Character\n\n- [ ] Bank\n- [ ] Deconstruct\n- [ ] Sell\n- [ ] Keep"),
    ("Material requirements","## Crafting project\n\n## Required and on hand\n\n- [ ] Gather missing materials\n- [ ] Check costs\n- [ ] Craft"),
    ("PvP strategy","## Objective and location\n\n## Group and builds\n\n## Approach\n\n## Fallback plan"),
    ("Character backstory","## Origins\n\n## Motivations\n\n## Allies and rivals\n\n## Adventures"),
];
fn dictionary() -> &'static std::collections::HashSet<&'static str> {
    static WORDS: std::sync::OnceLock<std::collections::HashSet<&'static str>> =
        std::sync::OnceLock::new();
    WORDS.get_or_init(|| include_str!("../../assets/english.txt").lines().collect())
}
pub(super) fn guesses(word: &str) -> Vec<String> {
    if !word.is_ascii() || word.len()>40{return vec![];}
    let mut out = vec![];
    let mut add = |s: String| {
        if dictionary().contains(s.as_str()) && !out.contains(&s) {
            out.push(s)
        }
    };
    for (i, _) in word.char_indices() {
        if i + 1 < word.len() {
            let mut b = word.as_bytes().to_vec();
            b.swap(i, i + 1);
            add(String::from_utf8(b).unwrap());
        }
        add(format!("{}{}", &word[..i], &word[i + 1..]));
    }
    for i in 0..=word.len() {
        for c in 'a'..='z' {
            add(format!("{}{c}{}", &word[..i], &word[i..]));
            if i < word.len() {
                add(format!("{}{c}{}", &word[..i], &word[i + 1..]))
            }
        }
    }
    // Rank common corrections ahead of obscure one-edit dictionary matches.
    let common=["the","and","that","with","this","from","have","were","your","there","their","they","which","when","what","where","then","because","receive","spelling","friend","word","build","shield","weapon","armor","companion","quest","level","damage"];
    out.sort_by_key(|x| (common.iter().position(|w|*w==x.as_str()).unwrap_or(100),x.len().abs_diff(word.len())));
    out.truncate(4);
    out
}
pub(super) fn misspellings(doc: &Doc, custom: &BTreeSet<String>) -> Vec<(Range<usize>, String)> {
    let txt = doc.text();
    let mut offset = 0;
    let mut i = 0;
    let mut results = vec![];
    for (byte, word) in txt.unicode_word_indices() {
        if word.len() < 2
            || word.len() > 40
            || !word.bytes().all(|b| b.is_ascii_alphabetic() || b == 39)
        {
            continue;
        }
        let w = word.to_ascii_lowercase();
        if custom.contains(&w) || dictionary().contains(w.as_str()) ||
            matches!(w.as_str(),"tamriel"|"eso"|"bastian"|"mirri"|"azandar"|"tanlorin"|"zerith"|"weyrest"|"elsweyr"|"argonian"|"dragonknight"|"nightblade"|"undaunted"|"khajiit"|"dunmer"|"telvanni") {
            continue;
        }
        while offset < byte && i < doc.len() {
            offset += doc.0[i].s.len();
            i += 1;
        }
        if offset != byte || i + word.len() > doc.len() || !doc.0[i].style.link.is_empty() || doc.0[i].style.font==2 {
            continue;
        }
        results.push((i..i + word.len(), word.into()));

    }
    results
}
pub(super) fn progress(d: &Doc) -> (usize, usize) {
    let mut total = 0;
    let mut done = 0;
    for (_, b) in d.rows() {
        if matches!(b.kind, 6 | 7) {
            total += 1;
            done += usize::from(b.kind == 7)
        }
    }
    (done, total)
}
pub(super) fn folders(b: &Book) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for n in &b.notes {
        let mut path = String::new();
        for part in n.folder.split('/').take(8).filter(|s| !s.is_empty()) {
            if !path.is_empty() {
                path.push('/')
            }
            path.push_str(part);
            set.insert(path.clone());
        }
    }
    set
}
impl Editor {
    pub(super) fn tab_bar(&self) -> Element<'_, Msg> {
        let mut bar = row![].spacing(5);
        for &i in &self.extra.tabs {
            let Some(note) = self.book.notes.get(i) else {
                continue;
            };
            let label = if note.title.is_empty() {
                "Untitled".to_string()
            } else {
                note.title.chars().take(18).collect()
            };
            bar = bar.push(
                row![
                    action(label, Select(i)).style(if i == self.book.active {
                        button::primary
                    } else {
                        button::secondary
                    }),
                    action("×", Extra(CloseTab(i))).style(button::text)
                ]
                .align_y(Alignment::Center),
            )
        }
        scrollable(bar)
            .direction(iced::widget::scrollable::Direction::Horizontal(
                Default::default(),
            ))
            .height(43)
            .into()
    }
    pub(super) fn extra_view(&self) -> Element<'_, Msg> {
        let title = match self.tool {
            6 => "Folders",
            7 => "Templates",
            8 => "Internal links",
            9 => "Contents",
            10 => "Spelling",
            11 => "Version history",
            12 => "Shortcuts",
            13 => "Document statistics",
            14 => "Find results",
            15 => "Print note",
            16 => "Dropped files",
            _ => "Note tools",
        };
        let mut list = column![].spacing(10);
        let input = |hint: &str| {
            text_input(hint, &self.extra.input)
                .on_input(|x| Extra(Input(x)))
                .padding(9)
        };
        match self.tool {
            7 => {
                list =
                    list.push("Create a new note from a template. Your current note stays open.");
                for (n,body) in LAYOUTS {
                    list = list.push(row![action(n, Extra(Use(format!("builtin/{n}")))).width(235),
                        text(body.lines().filter(|l|!l.is_empty()).take(3).map(|l|l.trim_start_matches("## ").trim_start_matches("- [ ] ")).collect::<Vec<_>>().join(" · ")).size(14)].spacing(10).align_y(Alignment::Center))
                }
                if !self.source {
                    list=list.push("Save the current layout and text. Images and attachments stay with the original note.").push(row![input("New template name"),action("Save template",Extra(Template))].spacing(8))
                }
                for n in self.extra.prefs.templates.keys() {
                    list = list.push(
                        row![
                            action(n, Extra(Use(format!("custom/{n}")))).width(Fill),
                            action("Remove", Extra(RemoveTemplate(n.clone()))).style(button::text)
                        ]
                        .spacing(8),
                    )
                }
            }
            8 => {
                list=list.push(text(format!("Select text first or insert the record name. {}+click a link in the editor to open it.",command_label())));
                let mut targets: Vec<_> = self
                    .book
                    .notes
                    .iter()
                    .filter_map(|n| {
                        let id = files::id(val(&n.original, "id")).ok()?;
                        Some((format!("note/{id}"), format!("Note · {}", n.title)))
                    })
                    .collect();
                targets.extend(self.extra.records.iter().cloned());
                let links: BTreeSet<_> = self
                    .f
                    .doc
                    .0
                    .iter()
                    .filter_map(|a| a.style.link.strip_prefix("ecc:"))
                    .collect();
                for key in links {
                    let name = targets
                        .iter()
                        .find(|(id, _)| id == key)
                        .map_or("Unavailable record", |x| x.1.as_str());
                    list = list.push(action(format!("Open   {name}"), Extra(Follow(key.into()))))
                }
                list = list.push(input(
                    "Search notes, builds, companions, tests or achievements",
                ));
                let q = self.extra.input.to_lowercase();
                for (id, name) in targets
                    .into_iter()
                    .filter(|(_, n)| n.to_lowercase().contains(&q))
                    .take(80)
                {
                    list = list.push(
                        action(format!("+   {name}"), Extra(InsertLink(id, name)))
                            .style(button::secondary)
                            .width(Fill),
                    )
                }
            }
            9 => {
                list=list.push("Choose a heading to jump to it. Folding only changes the current view. Editing expands all sections.").push(action("Expand all",Extra(Expand)));
                let mut i = 0;
                for (line, b) in self.f.doc.rows() {
                    if (1..=3).contains(&b.kind) {
                        list = list.push(
                            row![
                                action(
                                    format!(
                                        "{}{}",
                                        "    ".repeat((b.kind - 1) as usize),
                                        string(line)
                                    ),
                                    Extra(Jump(i, i))
                                )
                                .style(button::secondary)
                                .width(Fill),
                                action(
                                    if self.extra.folds.contains(&i) {
                                        "Expand"
                                    } else {
                                        "Fold"
                                    },
                                    Extra(Fold(i))
                                )
                            ]
                            .spacing(10),
                        )
                    }
                    i += line.len() + 1;
                }
            }
            10 => {
                let words = misspellings(&self.f.doc, &self.extra.prefs.words);
                let last=words.len().saturating_sub(1)/12;
                let page=self.extra.spell_page.min(last);
                let mut nav=row![text(format!("Offline US English · {} flagged · Page {} of {}",words.len(),page+1,last+1))].spacing(8);
                if page>0 {nav=nav.push(action("Previous",Extra(SpellPage(page-1))));}
                if page<last {nav=nav.push(action("Next",Extra(SpellPage(page+1))));}
                list=list.push(nav.wrap()).push("Select a word to edit it, or choose a replacement.");
                if words.is_empty() {
                    list = list.push("No spelling flags found.")
                }
                for (range, word) in words.into_iter().skip(page*12).take(12) {
                    let mut r = row![
                        action(word.clone(), Extra(Jump(range.start, range.end))),
                        action("Add to dictionary", Extra(AddWord(word.clone())))
                            .style(button::secondary)
                    ]
                    .spacing(8);
                    for mut g in guesses(&word.to_ascii_lowercase()) {
                        if word.starts_with(char::is_uppercase) {
                            g[..1].make_ascii_uppercase()
                        }
                        r = r.push(
                            action(g.clone(), Extra(Correct(range.start, range.end, g)))
                                .style(button::text),
                        )
                    }
                    list = list.push(r.wrap())
                }
                list = list.push("Personal dictionary · select a word to remove it");
                for w in &self.extra.prefs.words {
                    list = list.push(
                        action(format!("×   {w}"), Extra(Forget(w.clone())))
                            .style(button::secondary),
                    )
                }
            }
            11 => {
                list=list.push("Up to 10 previous saves per note within 4 MiB across the notebook. Versions stay on this device. Restoring replaces this note’s title, body and Markdown draft. Attachments stay unchanged.");
                let mut count = 0;
                for (i, v) in
                    self.extra.versions.iter().enumerate().filter(|(_, v)| {
                        v["id"].is_string() && v["id"] == self.note().original["id"]
                    })
                {
                    count += 1;
                    list = list.push(
                        action(
                            format!("{}   ·   {}", val(v, "time"), val(v, "title")),
                            Extra(Review(i)),
                        )
                        .style(button::secondary),
                    );
                    if self.extra.review == Some(i) {
                        let sample = v["nativeDraft"]
                            .as_str()
                            .unwrap_or_else(|| val(v, "content"))
                            .chars()
                            .take(1200)
                            .collect::<String>();
                        list = list
                            .push(text(sample))
                            .push(action("Restore this version", Extra(Restore(i))))
                    }
                }
                if count == 0 {
                    list = list.push("No earlier version of this note has been saved.")
                }
            }
            12 => {
                list=list.push(text(format!("Choose a letter to use with {} in the writing area. Assigning a used letter swaps the two shortcuts. Clipboard keys stay reserved.",command_label())));
                for (i, (name, _)) in COMMANDS.iter().enumerate() {
                    list = list.push(
                        row![
                            text(*name).width(180),
                            text(format!("{} +", command_label())),
                            crate::keys::picker(
                                KEYS.map(String::from),
                                Some(self.key(i).to_owned()),
                                move |k| Extra(Bind(i, k))
                            )
                            .width(104)
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                    )
                }
            }
            13 => {
                let d = &self.f.doc;
                let t = d.text();
                let w = t.unicode_words().count();
                let (done, total) = progress(d);
                for (label, value) in [
                    ("Words", w),
                    ("Characters", d.len()),
                    (
                        "Characters without spaces",
                        t.graphemes(true).filter(|g| !g.trim().is_empty()).count(),
                    ),
                    ("Paragraphs", d.rows().count()),
                    (
                        "Headings",
                        d.rows().filter(|(_, b)| (1..=3).contains(&b.kind)).count(),
                    ),
                    (
                        "Images",
                        d.rows().filter(|(_, b)| !b.image.is_empty()).count(),
                    ),
                    ("Attachments", self.note().attachments.len()),
                    (
                        "Reading time in minutes at 200 words/minute",
                        w.div_ceil(200),
                    ),
                ] {
                    list = list.push(row![
                        text(label).width(Fill),
                        text(value.to_string()).size(19)
                    ])
                }
                if total > 0 {
                    list = list.push(text(format!(
                        "Checklist   {done}/{total}   ·   {}%",
                        done * 100 / total
                    )))
                }
            }
            14 => {
                list = list.push("Select a match to jump to it. Showing up to 200 matches.");
                for (index, r) in self.f.matches(&self.find).iter().take(200).enumerate() {
                    let d = &self.f.doc;
                    let sample =
                        string(&d.0[r.start.saturating_sub(32)..(r.end + 45).min(d.len())])
                            .replace('\n', " ");
                    list = list.push(
                        action(
                            format!("{}   {}", index + 1, sample),
                            Extra(Jump(r.start, r.end)),
                        )
                        .style(button::secondary)
                        .width(Fill),
                    )
                }
            }
            15 => {
                list=list.push("Full notes include folded sections and inline pictures. Attachments are excluded. Check the default printer. Each job allows 100 pages, 100,000 characters and 5,000 lines. Select text to print in sections.").push(action("Print with system default",Extra(Print))).push(action("Save PDF instead",Dialog(6)).style(button::secondary));
                if !self.f.range().is_empty() {
                    list = list
                        .push(action("Print selected text", Extra(PrintSelection)))
                        .push(action("Save selection as PDF", Dialog(7)));
                }
            }
            16 => {
                for p in &self.extra.dropped {
                    list = list.push(text(
                        p.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string(),
                    ))
                }
                list = list.push(action("Attach files", Extra(AttachDrop(false))));
                if !self.source {
                    list = list.push(action(
                        "Insert pictures and attach other files",
                        Extra(AttachDrop(true)),
                    ))
                }
            }
            _ => {
                for (id, label, detail) in [
                    (6, "Move note", "Choose a folder or create a new one"),
                    (7, "Templates", "Start from a layout or reuse this note"),
                    (
                        8,
                        "Internal links",
                        "Connect notes and Command Center records",
                    ),
                    (9, "Contents", "Jump to headings or fold sections"),
                    (10, "Spelling", "Check English and manage your own words"),
                    (11, "Version history", "Preview and restore this note"),
                    (12, "Shortcuts", "Customize keyboard commands"),
                    (
                        13,
                        "Statistics",
                        "Word count, checklist progress and reading time",
                    ),
                    (15, "Print", "Print the note or save a PDF"),
                ] {
                    if self.source && matches!(id, 8 | 9) {
                        continue;
                    }
                    list = list.push(
                        row![
                            action(label, Tools(id)).width(195).style(button::secondary),
                            text(detail)
                        ]
                        .align_y(Alignment::Center)
                        .spacing(16),
                    )
                }
                list = list.push(action("Full-screen writing", Extra(Focus)));
            }
        }
        let head = row![
            text(title).size(23),
            horizontal_space(),
            action("All tools", Tools(5)).style(button::text),
            action("Back to editor", Tools(0))
        ]
        .align_y(Alignment::Center)
        .spacing(8);
        column![
            head,
            scrollable(list.padding(8)).height(Fill),
            text(&self.status).size(14)
        ]
        .spacing(12)
        .padding(18)
        .height(Fill)
        .into()
    }
}

fn command_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Ctrl"
    }
}

#[test]
fn whole_note_spelling_and_ranking(){
    let d=Doc::plain(&"zzqxyyz ".repeat(50));
    assert_eq!(misspellings(&d,&Default::default()).len(),50);
    for typo in ["teh","tge"]{assert_eq!(guesses(typo).first().map(String::as_str),Some("the"));}
    assert!(misspellings(&d,&BTreeSet::from(["zzqxyyz".into()])).is_empty());
    for (name,body) in LAYOUTS{
        assert!(formats::markdown(&format!("# {name}\n\n{body}")).text().contains(name));
    }
}
