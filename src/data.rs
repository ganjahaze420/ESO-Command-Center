use serde::{Deserialize, Serialize};
use serde_json::Value;
pub const WORK_LIMIT: usize = 50 * 1024 * 1024;
pub use crate::platform::private_dir;
pub fn bounded(p: &Path, limit: usize) -> io::Result<Vec<u8>> {
    use std::io::Read;
    let f = crate::platform::reader(p)?;
    let meta = f.metadata()?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(io::Error::other(format!(
            "Choose a regular file up to {} MiB",
            limit >> 20
        )));
    }
    let mut bytes = Vec::new();
    f.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::other("File grew beyond the size limit"));
    }
    Ok(bytes)
}

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub struct Reference {
    pub data: Value,
    pub origin: String,
    pub warning: String,
}
impl Reference {
    pub fn load() -> Self {
        let path = std::env::var_os("ESO_REFERENCE")
            .map(PathBuf::from)
            .or_else(|| {
                dirs::document_dir()
                    .or_else(|| dirs::home_dir().map(|p| p.join("Documents")))
                    .map(|p| p.join("ESO Command Center/app-data.json"))
            });
        let mut warning = String::new();
        if let Some(p) = path {
            match bounded(&p, WORK_LIMIT)
                .map_err(|e| e.to_string())
                .and_then(|bytes| parse(&bytes))
            {
                Ok(data) => {
                    return Self {
                        data,
                        origin: p.display().to_string(),
                        warning,
                    }
                }
                Err(e) => {
                    warning = format!(
                        "Could not preview {} ({e}). Showing starter records.",
                        p.display()
                    )
                }
            }
        }
        Self {
            data: parse(include_bytes!("../assets/starter.json")).expect("bundled starter"),
            origin: "Prototype starter records".into(),
            warning,
        }
    }
    pub fn rows(&self, key: &str) -> &[Value] {
        self.data[key]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}
pub fn parse(bytes: &[u8]) -> Result<Value, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if v["schemaVersion"] != 1 || !v["items"].is_array() {
        return Err("Expected a version 1 app-data.json".into());
    }
    Ok(v)
}

#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Planner {
    pub tasks: Vec<Entry>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub title: String,
    pub done: bool,
}

pub fn location() -> io::Result<PathBuf> {
    Ok(dirs::data_local_dir()
        .ok_or_else(|| io::Error::other("No local data directory"))?
        .join("eso-command-center-native/planner-v1.json"))
}
impl Planner {
    pub fn load(p: &Path) -> io::Result<Self> {
        match bounded(p, WORK_LIMIT) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    pub fn save_checked(&self, p: &Path, previous: &Self) -> io::Result<()> {
        let root = p
            .parent()
            .ok_or_else(|| io::Error::other("Missing folder"))?;
        private_dir(root)?;
        let guard = crate::platform::lock(&root.join("workspace.lock"))?;
        guard
            .try_lock()
            .map_err(|_| io::Error::other("A save is in progress. Try again."))?;
        if root.join("pending-import-v1.json").try_exists()? || Self::load(p)? != *previous {
            return Err(io::Error::other(
                "Checklist changed in another window. Copy any draft and reopen the app",
            ));
        }
        self.save(p)
    }
    pub fn save(&self, p: &Path) -> io::Result<()> {
        let dir = p
            .parent()
            .ok_or_else(|| io::Error::other("Missing folder"))?;
        private_dir(dir)?;
        let bytes = serde_json::to_vec(self)?;
        if bytes.len() > WORK_LIMIT {
            return Err(io::Error::other(
                "Checklist exceeds the 50 MiB backup limit",
            ));
        }
        let (tmp, mut out) = temporary(p)?;
        let result = (|| {
            out.write_all(&bytes)?;
            out.sync_all()?;
            crate::platform::publish(&tmp, p, true)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}
pub(crate) fn temporary(dest: &Path) -> io::Result<(std::path::PathBuf, fs::File)> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    for _ in 0..32 {
        let path = dest.with_extension(format!(
            "{}.{}.{}.tmp",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match crate::platform::create(&path) {
            Ok(f) => return Ok((path, f)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("Cannot reserve a temporary file"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prototype() {
        let d = parse(include_bytes!("../assets/starter.json")).unwrap();
        assert_eq!(d["companions"].as_array().unwrap().len(), 8);
        assert_eq!(d["items"].as_array().unwrap().len(), 18);
        assert!(parse(br#"{"schemaVersion":2,"items":[]}"#).is_err());
    }
    #[test]
    fn roundtrip() {
        let path = std::env::temp_dir().join(format!("eso-test-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let p = path.join("planner.json");
        let mut a = Planner::load(&p).unwrap();
        a.tasks.push(Entry {
            title: "Check Sharp’s gear".into(),
            done: false,
        });
        a.save(&p).unwrap();
        a.tasks[0].done = true;
        a.save(&p).unwrap();
        assert_eq!(a, Planner::load(&p).unwrap());
        fs::write(&p, b"invalid").unwrap();
        assert!(Planner::load(&p).is_err());
        assert_eq!(fs::read(&p).unwrap(), b"invalid");
        fs::remove_file(p).unwrap();
        fs::remove_dir(path).unwrap();
    }
}
