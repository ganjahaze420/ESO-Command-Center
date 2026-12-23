// Only inspect fixed application directories. Never recursively remove a tree.
use crate::{
    data, platform,
    store::{Result, Store},
    App, Msg,
};
use iced::Task;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    path::{Path, PathBuf},
};
const MARK: &str = "deletion-pending-v1";
const DIRS: [&str; 5] = [
    "",
    "notes-v1",
    "notes-v1/files",
    "notes-v1/images",
    "journal-v1/files",
];
const DOCS: [&str; 6] = [
    "placement-v1",
    "workspace-v1",
    "previous-v1",
    "before-import-v1",
    "pending-import-v1",
    "planner-v1",
];
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn real(path: &Path) -> Result<()> {
    if platform::is_link(path) {
        return Err("Unexpected storage link. Check the application data folder.".into());
    }
    Ok(())
}
fn check_dir(root: &Path, dir: &Path) -> Result<()> {
    real(root)?;
    let mut p = root.to_owned();
    for c in dir.strip_prefix(root).map_err(err)?.components() {
        p.push(c);
        real(&p)?;
    }
    Ok(())
}
fn numeric(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}
fn generated(s: &str) -> bool {
    (numeric(s) && (16..=20).contains(&s.len()))
        || (s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
}
fn media(dir: &str, name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    if dir.ends_with("/images") {
        if ext != "png" {
            return false;
        }
    } else if crate::notes::files::extension(Path::new(name)).is_err() {
        return false;
    }
    crate::notes::files::blob_id(stem).is_ok()
        || stem
            .strip_prefix(if dir.ends_with("/images") {
                "i"
            } else {
                "att_"
            })
            .is_some_and(generated)
}
fn owned(dir: &str, n: &str) -> bool {
    if dir.contains('/') {
        return media(dir, n);
    }
    if dir.is_empty() && (n == "setup-skipped" || n == crate::privacy::FILE) {
        return true;
    }
    let Some(s) = n.strip_suffix(".json") else {
        return false;
    };
    if dir.is_empty() {
        DOCS.contains(&s) || s.strip_prefix("unreadable-").is_some_and(generated)
    } else {
        s == "before-phase8c" || s.strip_prefix("unsaved-").is_some_and(generated)
    }
}
fn temporary(dir: &str, n: &str) -> bool {
    let Some(s) = n.strip_suffix(".tmp") else {
        return false;
    };
    let mut bits = s.rsplitn(4, '.');
    if !(0..3).all(|_| bits.next().is_some_and(numeric)) {
        return false;
    }
    let Some(stem) = bits.next() else {
        return false;
    };
    owned(dir, &format!("{stem}.json"))
        || owned(dir, &format!("{stem}.png"))
        || (dir.is_empty() && matches!(stem, "setup-skipped" | "app-lock-v1" | "deletion-pending-v1"))
}
type Plan = BTreeMap<PathBuf, u64>;
// A conservative union across every JSON string also covers drafts, embedded
// documents, previous notes, version history, shared blobs and recovery books.
fn references(value: &Value, keep: &mut BTreeSet<String>) {
    match value {
        Value::String(s) => {
            for key in s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
                if (16..=68).contains(&key.len()) {
                    keep.insert(key.to_ascii_lowercase());
                }
            }
        }
        Value::Object(o) => o.values().for_each(|v| references(v, keep)),
        Value::Array(a) => a.iter().for_each(|v| references(v, keep)),
        _ => {}
    }
}
fn inventory(root: &Path, wipe: bool) -> Result<Plan> {
    let mut plan = Plan::new();
    let mut keep = BTreeSet::new();
    let mut live = false;
    for dir in DIRS {
        let base = root.join(dir);
        check_dir(root, &base)?;
        if !base.try_exists().map_err(err)? {
            continue;
        }
        for entry in fs::read_dir(&base).map_err(err)? {
            let entry = entry.map_err(err)?;
            let path = entry.path();
            let Some(n) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            let temp = temporary(dir, n);
            if !owned(dir, n) && !temp {
                if !wipe && !dir.contains('/') && n.ends_with(".json") {
                    return Err("Unrecognized recovery data. No media removed.".into());
                }
                continue;
            }
            real(&path)?;
            let meta = fs::symlink_metadata(&path).map_err(err)?;
            if !meta.is_file() {
                return Err("Expected a regular application file.".into());
            }
            if wipe {
                plan.insert(path, meta.len());
                continue;
            }
            if temp || n == "pending-import-v1.json" || n.starts_with("unreadable-") {
                return Err(
                    "Unfinished or unreadable recovery data. Resolve it before cleanup.".into(),
                );
            }
            if dir.contains('/') {
                let stem = path
                    .file_stem()
                    .unwrap()
                    .to_string_lossy()
                    .to_ascii_lowercase();
                if !keep.contains(&stem) {
                    plan.insert(path, meta.len());
                }
            } else if n.ends_with(".json") && n != "planner-v1.json" {
                let b = data::bounded(&path, 110 << 20).map_err(err)?;
                let value: Value = serde_json::from_slice(&b).map_err(err)?;
                if n.starts_with("unsaved-") {
                    if !value["notes"].is_array() {
                        return Err("Invalid rescue notebook.".into());
                    }
                } else {
                    let v = if n == "before-import-v1.json" {
                        &value["workspace"]
                    } else {
                        &value
                    };
                    crate::backup::validate(v)?;
                }
                references(&value, &mut keep);
                live |= n == "workspace-v1.json";
            }
        }
    }
    if !wipe && !live {
        return Err("No saved workspace to scan.".into());
    }
    Ok(plan)
}
fn remove(root: &Path, plan: &Plan) -> Result<()> {
    let mut bytes = 0;
    for (count, (path, size)) in plan.iter().enumerate() {
        let step = || -> Result<()> {
            check_dir(root, path.parent().ok_or("Missing directory")?)?;
            real(path)?;
            let meta = fs::symlink_metadata(path).map_err(err)?;
            if !meta.is_file() || meta.len() != *size {
                return Err("File changed.".into());
            }
            fs::remove_file(path).map_err(err)?;
            Ok(())
        };
        step().map_err(|e| format!("Stopped after removing {count} files ({bytes} bytes). {e}"))?;
        bytes += size;
    }
    Ok(())
}
fn wipe(root: &Path) -> Result<()> {
    wipe_using(root, remove)
}
fn wipe_using(root: &Path, delete: impl FnOnce(&Path, &Plan) -> Result<()>) -> Result<()> {
    let marker = root.join(MARK);
    real(&marker)?;
    let plan = inventory(root, true)?;
    if !marker.try_exists().map_err(err)? {
        crate::store::atomic(&marker, b"1")?;
    }
    delete(root, &plan)?;
    if !inventory(root, true)?.is_empty() {
        return Err("Storage changed. Retry deletion.".into());
    }
    for dir in DIRS.into_iter().rev() {
        let p = root.join(dir);
        if p.is_dir() {
            platform::sync_dir(&p).map_err(err)?
        }
    }
    fs::remove_file(marker).map_err(err)?;
    platform::sync_dir(root).map_err(err)
}
#[derive(Default)]
pub struct State {
    session: Option<File>,
    pub screen: Screen,
    pub status: String,
}
#[derive(Default)]
pub enum Screen {
    #[default]
    Idle,
    Review(Plan),
    Phrase(String),
    Confirm,
    Interrupted,
    Stopped,
    Closing,
}
#[derive(Clone, Debug)]
pub enum Action {
    Scan,
    Clean,
    Begin,
    Type(String),
    Next,
    Delete,
    Cancel,
    Exit,
}
impl State {
    #[cfg(not(test))]
    pub fn stopped(status: String) -> Self {
        Self {
            session: None,
            screen: Screen::Stopped,
            status,
        }
    }
    pub fn start(root: &Path) -> Result<Self> {
        real(root)?;
        data::private_dir(root).map_err(err)?;
        let file = platform::lock(&root.join("maintenance.lock")).map_err(err)?;
        file.try_lock_shared()
            .map_err(|_| "Storage maintenance in progress. Reopen after it finishes.")?;
        let marker = root.join(MARK);
        real(&marker)?;
        let screen = if marker.try_exists().map_err(err)? {
            Screen::Interrupted
        } else {
            Screen::Idle
        };
        Ok(Self {
            session: Some(file),
            screen,
            status: String::new(),
        })
    }
    pub fn active(&self) -> bool {
        !matches!(self.screen, Screen::Idle)
    }
    pub(crate) fn exclusive<T>(&mut self, store: &Store, f: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
        let root = store.path.parent().ok_or("Missing storage")?;
        real(root)?;
        let _guard = store.lock()?;
        let file = self.session.as_ref().ok_or("Restart before maintenance.")?;
        file.unlock().map_err(err)?;
        let result = match file.try_lock() {
            Ok(()) => {
                let r = f(root);
                file.unlock().map_err(err)?;
                r
            }
            Err(_) => Err("Close other Command Center windows and try again.".into()),
        };
        if file.try_lock_shared().is_err() {
            self.screen = Screen::Stopped;
            return Err("Storage is busy. Close and restart.".into());
        }
        result
    }
}
impl App {
    pub fn maintain(&mut self, a: Action) -> Task<Msg> {
        use Action::*;
        use Screen::*;
        let state = &mut self.maintenance;
        if matches!(state.screen, Closing) {
            return iced::exit();
        }
        if matches!(a, Exit) && matches!(state.screen, Stopped | Interrupted) {
            return iced::exit();
        }
        if matches!(state.screen, Stopped) {
            return Task::none();
        }
        if !state.active()
            && (self.page != 13
                || self.prefs.is_some()
                || self.setup.is_some()
                || self.editor.is_some()
                || self.form.is_some()
                || self.tasks.draft.is_some()
                || self.player.page == crate::player::Page::Editor
                || matches!(
                    self.companions.screen,
                    crate::companions::Screen::Build | crate::companions::Screen::Identity
                )
                || self.achievements.editing()
                || self.crafting.editing()
                || self.economy.form.is_some()
                || self.journal.editing()
                || self.backups.busy
                || self.backups.prompt.is_some()
                || self.backups.pending.is_some()
                || self.backups.reviewing_history)
        {
            return Task::none();
        }
        let root = self.store.path.with_file_name(MARK);
        let interrupted = || root.try_exists().unwrap_or(true);
        let result = match (&state.screen, a) {
            (Idle, Scan) if self.store.native && !self.store.blocked => state
                .exclusive(&self.store, |root| inventory(root, false))
                .map(Review),
            (Review(plan), Clean) if !plan.is_empty() => {
                let expected = plan.clone();
                let bytes = expected.values().sum::<u64>();
                let r = state.exclusive(&self.store, |root| {
                    if inventory(root, false)? != expected {
                        return Err("Files changed. Scan again.".into());
                    }
                    remove(root, &expected)
                });
                state.status = match r {
                    Ok(()) => format!("Removed {} files ({bytes} bytes).", expected.len()),
                    Err(e) => e,
                };
                if !matches!(state.screen, Stopped) {
                    state.screen = Idle
                }
                return Task::none();
            }
            (Idle | Interrupted, Begin) => Ok(Phrase(String::new())),
            (Phrase(_), Type(s)) => Ok(Phrase(s)),
            (Phrase(s), Next) if s == "DELETE" => Ok(Confirm),
            (Confirm, Delete) => match state.exclusive(&self.store, wipe) {
                Ok(()) => {
                    state.screen = Closing;
                    return iced::exit();
                }
                Err(e) => Err(format!("Deletion incomplete. {e}")),
            },
            (Review(_) | Phrase(_) | Confirm, Cancel) => {
                Ok(if interrupted() { Interrupted } else { Idle })
            }
            _ => return Task::none(),
        };
        match result {
            Ok(s) => {
                state.status.clear();
                state.screen = s
            }
            Err(e) => {
                state.status = e;
                if !matches!(state.screen, Stopped) {
                    state.screen = if interrupted() { Interrupted } else { Idle }
                }
            }
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use Action::*;
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn app() -> (Temp, App) {
        let root = crate::test_support::temp_dir("ecc-storage");
        let mut app = App::default();
        app.maintenance = State::start(&root).unwrap();
        app.store = Store::open(root.join("workspace-v1.json"), &mut app.reference);
        app.store
            .start(&mut app.reference, crate::setup::fresh())
            .unwrap();
        app.setup = None;
        app.page = 13;
        app.path = Some(root.join("planner-v1.json"));
        (Temp(root), app)
    }
    fn act(a: &mut App, m: Action) {
        let _ = a.update(Msg::Maintenance(m));
        let _ = a.view();
    }
    fn file(root: &Path, name: &str) -> PathBuf {
        let p = root.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, b"test").unwrap();
        p
    }
    #[test]
    fn media_history_rescan_and_cancel() {
        let (d, mut a) = app();
        let root = &d.0;
        let blob = format!("b{}", "a".repeat(64));
        let shared = file(root, &format!("journal-v1/files/{blob}.txt"));
        let image = file(root, "notes-v1/images/i1234567890123456789.png");
        let draft = file(root, "notes-v1/files/att_1234567890123456789.txt");
        let unused = file(root, "journal-v1/files/att_1234567890123456790.log");
        let unknown = file(root, "notes-v1/files/holiday.jpg");
        let mut v = crate::setup::fresh();
        v["nativePreviousNotes"] = json!([{"title":"old","content":"i1234567890123456789"}]);
        fs::write(root.join("previous-v1.json"), v.to_string()).unwrap();
        v["playerTests"] = json!([{"id":"test","attachments":[{"id":format!("{blob}_1"),"nativeBlob":blob,"nativeFile":true,"name":"one.txt"}]}]);
        fs::write(
            root.join("before-import-v1.json"),
            json!({"workspace":v}).to_string(),
        )
        .unwrap();
        let rescue = root.join("notes-v1/unsaved-1234567890123456789.json");
        fs::write(
            &rescue,
            json!({"notes":[{"id":"att_1234567890123456789"}]}).to_string(),
        )
        .unwrap();
        act(&mut a, Scan);
        assert!(
            matches!(&a.maintenance.screen,Screen::Review(p) if p.len()==1&&p.contains_key(&unused)),
            "{}",
            a.maintenance.status
        );
        act(&mut a, Cancel);
        assert!(unused.exists());
        act(&mut a, Scan);
        fs::write(&rescue, b"broken").unwrap();
        act(&mut a, Clean);
        assert!(unused.exists());
        fs::write(
            &rescue,
            json!({"notes":[{"id":"att_1234567890123456789"}]}).to_string(),
        )
        .unwrap();
        act(&mut a, Scan);
        act(&mut a, Clean);
        assert!(!unused.exists());
        for p in [shared, draft, unknown, image] {
            assert!(p.exists())
        }
    }
    #[test]
    fn deletion_requires_two_steps_and_exclusive_use() {
        let (d, mut a) = app();
        let root = &d.0;
        let workspace = a.store.path.clone();
        let personal = file(root, "family.txt");
        let exported = file(root, "backup.eccbackup");
        let managed = [
            "notes-v1/images/i1234567890123456789.png",
            "journal-v1/files/att_1234567890123456789.log",
            "setup-skipped",
            "planner-v1.json",
            "previous-v1.json",
            "before-import-v1.json",
            "workspace-v1.123.1234567890123456789.1.tmp",
            "notes-v1/unsaved-1234567890123456789.json",
        ]
        .map(|s| file(root, s));
        for m in [
            Begin,
            Type("delete".into()),
            Next,
            Delete,
            Cancel,
            Begin,
            Type("DELETE".into()),
            Next,
            Cancel,
            Delete,
        ] {
            act(&mut a, m)
        }
        assert!(workspace.exists());
        let other = State::start(root).unwrap();
        for m in [Begin, Type("DELETE".into()), Next, Delete] {
            act(&mut a, m)
        }
        assert!(workspace.exists() && a.maintenance.status.contains("Close other"));
        drop(other);
        for m in [Begin, Type("DELETE".into()), Next, Delete] {
            act(&mut a, m)
        }
        assert!(
            matches!(a.maintenance.screen, Screen::Closing),
            "{}",
            a.maintenance.status
        );
        assert!(!workspace.exists() && managed.iter().all(|p| !p.exists()));
        assert!(personal.exists() && exported.exists());
        assert!(Store::open(workspace, &mut a.reference).needs_setup());
    }
    #[test]
    fn interrupted_wipe_requires_fresh_confirmation() {
        let (d, mut a) = app();
        file(&d.0, "pending-import-v1.json");
        let failed = wipe_using(&d.0, |_, plan| {
            fs::remove_file(plan.keys().next().unwrap()).unwrap();
            Err("Simulated interrupted deletion".into())
        });
        assert!(failed.is_err() && d.0.join(MARK).exists());
        a.maintenance = State::start(&d.0).unwrap();
        act(&mut a, Delete);
        act(&mut a, Begin);
        act(&mut a, Cancel);
        assert!(a.store.path.exists() && matches!(a.maintenance.screen, Screen::Interrupted));
        for m in [Begin, Type("DELETE".into()), Next, Delete] {
            act(&mut a, m)
        }
        assert!(!a.store.path.exists() && !d.0.join(MARK).exists());
    }
    #[cfg(unix)]
    #[test]
    fn redirected_media_and_pending_import_block_cleanup() {
        let (d, mut a) = app();
        let external = Temp(crate::test_support::temp_dir("external"));
        let p = file(&external.0, "files/att_1234567890123456789.log");
        std::os::unix::fs::symlink(&external.0, d.0.join("notes-v1")).unwrap();
        act(&mut a, Scan);
        assert!(!a.maintenance.active());
        assert!(wipe(&d.0).is_err() && p.exists() && a.store.path.exists());
        fs::remove_file(d.0.join("notes-v1")).unwrap();
        file(&d.0, "pending-import-v1.json");
        assert!(inventory(&d.0, false).is_err());
    }
}
