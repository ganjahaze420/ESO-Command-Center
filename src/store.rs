// Native workspace files never point to the original save.
use crate::data::{bounded, parse, Reference, WORK_LIMIT};
use serde_json::Value;
use std::{
    collections::HashSet,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};
pub type Result<T> = std::result::Result<T, String>;
pub struct Store {
    pub path: PathBuf,
    pub native: bool,
    pub blocked: bool,
    pub notice: String,
}
fn err(e: std::io::Error) -> String {
    e.to_string()
}
pub(crate) fn checked(bytes: &[u8]) -> Result<Value> {
    let v = parse(bytes)?;
    if !v["settings"].is_null() && !v["settings"].is_object() {
        return Err("Expected a settings object".into());
    }
    for key in [
        "nativeWidgets",
        "nativeWidgetSizes",
        "nativeTaskFilters",
        "nativeCollapsedTasks",
    ] {
        let item = &v["settings"][key];
        if !item.is_null()
            && !(if key == "nativeCollapsedTasks" {
                item.is_array()
            } else {
                item.is_object()
            })
        {
            return Err(format!("Invalid {key} setting"));
        }
    }
    for k in [
        "characters",
        "items",
        "playerBuilds",
        "companions",
        "playerTests",
        "companionTests",
        "research",
        "notes",
        "achievements",
        "adventures",
        "transactions",
    ] {
        if k != "characters" && v.get(k).is_none() {
            continue;
        }
        let rows = v[k]
            .as_array()
            .ok_or_else(|| format!("Expected a list for {k}."))?;
        let mut ids = HashSet::new();
        for row in rows {
            if !row.is_object() {
                return Err(format!("Invalid {k} record."));
            }
            if k != "characters" {
                if let Some(id) = row.get("id").filter(|id| !id.is_null()) {
                    let key = id
                        .as_str()
                        .ok_or_else(|| format!("Expected a text identifier in {k}"))?;
                    if key.trim().is_empty() || !ids.insert(key) {
                        return Err(format!("Empty or duplicate identifier in {k}"));
                    }
                }
            }
            for (group, field) in [
                ("companions", "builds"),
                ("items", "subtasks"),
                ("notes", "attachments"),
                ("playerTests", "attachments"),
                ("companionTests", "attachments"),
            ] {
                if group != k || row[field].is_null() {
                    continue;
                }
                let entries = row[field]
                    .as_array()
                    .ok_or_else(|| format!("Expected a list of {field} in {k}"))?;
                let mut nested = HashSet::new();
                for e in entries {
                    if !e.is_object() {
                        return Err(format!("Invalid {field} entry"));
                    }
                    if let Some(key) = e.get("id").filter(|x| !x.is_null()) {
                        let key = key
                            .as_str()
                            .ok_or_else(|| format!("Invalid identifier in {field}"))?;
                        if key.trim().is_empty() || !nested.insert(key) {
                            return Err(format!("Empty or duplicate ID in {field}"));
                        }
                    }
                }
            }
            if k == "characters" {
                let id = row["id"].as_str().unwrap_or("");
                if id.trim().is_empty()
                    || !ids.insert(id)
                    || row["name"].as_str().unwrap_or("").trim().is_empty()
                {
                    return Err("Each character needs a unique ID and a name.".into());
                }
                for key in ["role", "server", "className", "notes"] {
                    if row.get(key).is_some_and(|x| !x.is_string()) {
                        return Err(format!("Invalid character field {key}."));
                    }
                }
            }
        }
    }
    Ok(v)
}
fn read(p: &Path) -> Result<Value> {
    checked(&bounded(p, WORK_LIMIT * 2).map_err(err)?)
}
pub(crate) fn atomic(p: &Path, bytes: &[u8]) -> Result<()> {
    atomic_using(p, |f| f.write_all(bytes))
}
fn atomic_using(p: &Path, write: impl FnOnce(&mut File) -> std::io::Result<()>) -> Result<()> {
    let (tmp, mut f) = crate::data::temporary(p).map_err(err)?;
    let result = write(&mut f)
        .and_then(|_| f.sync_all())
        .and_then(|_| crate::platform::publish(&tmp, p, true));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(err)?;
    Ok(())
}
impl Store {
    pub fn open(path: PathBuf, reference: &mut Reference) -> Self {
        let mut store = Self {
            path,
            native: false,
            blocked: false,
            notice: String::new(),
        };
        if store.path.as_os_str().is_empty() {
            store.blocked = true;
            store.notice = "Local data folder unavailable.".into();
            return store;
        }
        if !matches!(store.path.try_exists(), Ok(false)) {
            match read(&store.path) {
                Ok(v) => store.activate(reference, v),
                Err(e) => {
                    store.blocked = true;
                    store.notice = format!(
                        "Native file locked ({e}). Preview only. Check Settings for recovery."
                    )
                }
            }
        } else if store.backup().exists() {
            store.blocked = true;
            store.notice = "Missing native file. Restore the previous copy in Settings.".into()
        }
        store
    }
    pub fn backup(&self) -> PathBuf {
        self.path.with_file_name("previous-v1.json")
    }
    fn activate(&mut self, r: &mut Reference, v: Value) {
        self.native = true;
        self.blocked = false;
        *r = Reference {
            data: v,
            origin: self.path.display().to_string(),
            warning: String::new(),
        };
    }
    pub(crate) fn lock(&self) -> Result<File> {
        let dir = self
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or("Missing folder")?;
        crate::data::private_dir(dir).map_err(err)?;
        let lock = crate::platform::lock(&dir.join("workspace.lock")).map_err(err)?;
        lock.try_lock()
            .map_err(|_| "Another save is running. Try again.")?;
        Ok(lock)
    }
    #[cfg(test)]
    pub fn create(&mut self, r: &mut Reference) -> Result<()> {
        if self.blocked || self.native || r.origin == "Prototype starter records" {
            return Err("Load your original save before creating a workspace.".into());
        }
        let _lock = self.lock()?;
        if self.path.try_exists().map_err(err)? || self.backup().try_exists().map_err(err)? {
            return Err("A native file already exists. Restart to reload.".into());
        }
        let bytes = bounded(Path::new(&r.origin), WORK_LIMIT).map_err(err)?;
        let v = checked(&bytes)?;
        crate::backup::validate(&v)?;
        if v != r.data {
            return Err("The source changed. Reload the preview first.".into());
        }
        atomic(&self.path, &bytes)?;
        self.activate(r, v);
        self.notice = "Native workspace created. Your original save is unchanged.".into();
        Ok(())
    }
    pub fn commit(&mut self, r: &mut Reference, next: Value) -> Result<()> {
        let mut next=next;
        crate::recovery::prune(&mut next);
        self.write_workspace(r, next, true)
    }
    pub fn write_workspace(&mut self, r: &mut Reference, next: Value, backup: bool) -> Result<()> {
        if !self.native || self.blocked {
            return Err("Read-only preview.".into());
        }
        let _lock = self.lock()?;
        let old = bounded(&self.path, WORK_LIMIT * 2).map_err(err)?;
        if checked(&old)? != r.data {
            return Err("The native file changed. Restart before saving.".into());
        }
        let bytes = serde_json::to_vec(&next).map_err(|e| e.to_string())?;
        checked(&bytes)?;
        if next["notes"] != r.data["notes"] {
            crate::notes::validate_backup(&next)?;
        }
        crate::backup::capacity(&next, bytes.len(), Some((&r.data, old.len())))?;
        if backup {
            atomic(&self.backup(), &old)?;
        }
        atomic(&self.path, &bytes)?;
        self.activate(r, next);
        Ok(())
    }
    pub fn restore(&mut self, r: &mut Reference) -> Result<()> {
        let previous = read(&self.backup())?;
        if self.native {
            self.commit(r, previous)?
        } else if self.blocked {
            let _lock = self.lock()?;
            if self.path.try_exists().map_err(err)? {
                let bad = bounded(&self.path, WORK_LIMIT * 2).map_err(err)?;
                if checked(&bad).is_ok() {
                    return Err("Valid native file found. Restart to reload.".into());
                }
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                atomic(
                    &self.path.with_file_name(format!("unreadable-{stamp}.json")),
                    &bad,
                )?;
            }
            atomic(
                &self.path,
                &serde_json::to_vec(&previous).map_err(|e| e.to_string())?,
            )?;
            self.activate(r, previous);
        } else {
            return Err("No native workspace to restore.".into());
        }
        self.notice = "Previous native data restored.".into();
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::characters::Form;
    use serde_json::json;
    fn fixture() -> Value {
        json!({"schemaVersion":1,"items":[{"characterId":"c","characterName":"Old"}],"characters":[{"name":"Old","id":"c","server":"NA","activeBuildId":"b","extra":42}],
"playerBuilds":[{"id":"b","characterId":"c","name":"Frost"}],"research":[{"characterId":"c","character":"Old"}],
"playerTests":[{"id":"t","playerBuildSnapshot":{"characterName":"Old"},"attachments":[{"name":"a.jpg"}]}],"custom":{"x":123}})
    }
    #[test]
    fn validate() {
        let mut d = fixture();
        d["characters"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"c","name":"Other"}));
        assert!(checked(&serde_json::to_vec(&d).unwrap()).is_err());
        assert!(checked(b"{}").is_err());
        assert!(Form::new(&fixture(), None)
            .unwrap()
            .apply(&fixture())
            .is_err());
    }
    #[test]
    fn native_cycle() {
        let dir = crate::test_support::temp_dir("eso-native-cycle");
        let original = dir.join("source.json");
        let path = dir.join("native.json");
        let data = fixture();
        let bytes = serde_json::to_vec_pretty(&data).unwrap();
        let mut r = Reference {
            data: data.clone(),
            origin: original.display().to_string(),
            warning: String::new(),
        };
        let mut store = Store::open(path.clone(), &mut r);
        assert!(store.commit(&mut r, data.clone()).is_err());
        fs::write(&original, b"bad").unwrap();
        assert!(store.create(&mut r).is_err());
        fs::write(&original, &bytes).unwrap();
        store.create(&mut r).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        let mut f = Form::new(&r.data, Some("c".into())).unwrap();
        f.values[0] = "New".into();
        let next = f.apply(&r.data).unwrap();
        assert_eq!(next["characters"][0]["extra"], 42);
        assert_eq!(next["characters"][0]["activeBuildId"], "b");
        assert_eq!(next["playerTests"], data["playerTests"]);
        assert_eq!(next["custom"], data["custom"]);
        assert_eq!(next["research"][0]["character"], "New");
        assert_eq!(next["items"][0]["characterName"], "New");
        store.commit(&mut r, next.clone()).unwrap();
        let mut store = Store::open(path.clone(), &mut r);
        assert!(store.native);
        assert_eq!(r.data, next);
        let mut add = Form::new(&r.data, None).unwrap();
        add.values[0] = "Second".into();
        let two = add.apply(&next).unwrap();
        assert_eq!(two["characters"].as_array().unwrap().len(), 2);
        store.commit(&mut r, two.clone()).unwrap();
        store.restore(&mut r).unwrap();
        assert_eq!(r.data, next);
        fs::write(&path, &bytes).unwrap();
        assert!(store.commit(&mut r, two.clone()).is_err());
        fs::write(&path, b"damaged").unwrap();
        let mut store = Store::open(path.clone(), &mut r);
        assert!(store.blocked);
        assert!(store.create(&mut r).is_err());
        store.restore(&mut r).unwrap();
        assert_eq!(read(&path).unwrap(), two);
        assert_eq!(fs::read(&original).unwrap(), bytes);
        assert!(fs::read_dir(&dir).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("unreadable-")));
        fs::remove_dir_all(dir).unwrap();
    }
}
impl Store {
    pub fn needs_setup(&self) -> bool {
        !self.native && !self.blocked && !self.path.with_file_name("setup-skipped").exists()
    }
    pub fn skip(&self) -> Result<()> {
        let _guard = self.lock()?;
        atomic(&self.path.with_file_name("setup-skipped"), b"1")
    }
    pub fn start(&mut self, r: &mut Reference, v: Value) -> Result<()> {
        if self.native || self.blocked {
            return Err("Workspace unavailable".into());
        }
        let _guard = self.lock()?;
        if self.path.try_exists().map_err(err)? || self.backup().try_exists().map_err(err)? {
            return Err("Existing workspace found. Restart before continuing.".into());
        }
        let bytes = serde_json::to_vec(&v).map_err(|e| e.to_string())?;
        crate::backup::validate(&v)?;
        atomic(&self.path, &bytes)?;
        self.activate(r, v);
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn partial_write_preserves_original() {
    let dir = crate::test_support::temp_dir("ecc-full");
    let path = dir.join("workspace-v1.json");
    let original = crate::setup::fresh();
    let bytes = serde_json::to_vec(&original).unwrap();
    atomic(&path, &bytes).unwrap();
    let failure = atomic_using(&path, |file| {
        file.write_all(b"{")?;
        Err(std::io::ErrorKind::StorageFull.into())
    });
    assert!(failure.is_err());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(read(&path).unwrap(), original);
    fs::remove_dir_all(dir).unwrap();
}
