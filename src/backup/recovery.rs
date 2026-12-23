use super::*;

// The workspace rename is the commit point. Only finish the checklist and
// recovery snapshot if the matching workspace actually reached disk.
fn finish(root: &Path) -> Result<()> {
    let marker = root.join(PENDING);
    let tx: Value = serde_json::from_slice(&load(&marker, 180 * MB)?).map_err(err)?;
    let path = root.join(WORK);
    if path.try_exists().map_err(err)?
        && tx["digest"] == hash(&crate::data::bounded(&path, 100 * MB).map_err(err)?)
    {
        if !tx["planner"].is_null() {
            atomic(&root.join(PLAN), &encode(&tx["planner"])?)?
        }
        let undo = root.join(UNDO);
        if !tx["before"].is_null() {
            atomic(&undo, &encode(&tx["before"])?)?
        } else if undo.try_exists().map_err(err)? {
            fs::remove_file(undo).map_err(err)?
        }
    }
    fs::remove_file(marker).map_err(err)?;
    crate::platform::sync_dir(root).map_err(err)
}
pub fn resume(path: &Path) -> Result<()> {
    if !path.with_file_name(PENDING).try_exists().map_err(err)? {
        return Ok(());
    }
    let lock = crate::platform::lock(&path.with_file_name("workspace.lock")).map_err(err)?;
    lock.try_lock().map_err(|_| "Another import is running.")?;
    if path.with_file_name(PENDING).exists() {
        finish(path.parent().ok_or("Missing workspace folder")?)?
    }
    Ok(())
}
pub fn install(store: &Store, old: &Value, planner: &Planner, prepared: &Prepared) -> Result<()> {
    let _lock = store.lock()?;
    let root = store.path.parent().ok_or("No workspace folder.")?;
    if root.join(PENDING).exists() {
        return Err("Restart to finish the previous import.".into());
    }
    let current = if store.path.try_exists().map_err(err)? {
        Some(crate::data::bounded(&store.path, 100 * MB).map_err(err)?)
    } else {
        None
    };
    if store.native {
        if checked(current.as_ref().ok_or("Missing workspace.")?)? != *old {
            return Err("Workspace changed. Restart before importing.".into());
        }
    } else if let Some(bytes) = &current {
        if !store.blocked || checked(bytes).is_ok() {
            return Err("Workspace changed. Restart before importing.".into());
        }
        let recovery = root.join(format!("unreadable-{}.json", hash(bytes)));
        if recovery.try_exists().map_err(err)? {
            if load(&recovery, 100 * MB)? != *bytes {
                return Err("Conflicting recovery copy.".into());
            }
        } else {
            atomic(&recovery, bytes)?;
        }
    }
    if Planner::load(&root.join(PLAN)).map_err(err)? != *planner {
        return Err("Checklist changed. Restart before importing.".into());
    }
    let mut next = prepared.data.clone();
    if let Some((v, _)) = crate::cycles::advance(&next, chrono::Utc::now(), true)? {
        next = v
    }
    next["nativeImportToken"] = json!(format!(
        "{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    validate(&next)?;
    let bytes = encode(&next)?;
    #[derive(serde::Serialize)]
    struct Snapshot<'a> {
        workspace: &'a Value,
        planner: &'a Planner,
    }
    #[derive(serde::Serialize)]
    struct Transaction<'a> {
        digest: String,
        before: Option<Snapshot<'a>>,
        planner: &'a Option<Planner>,
    }
    let before = if !prepared.undo && store.native {
        validate(old).map_err(|e| format!("Could not create a usable undo snapshot. {e}"))?;
        Some(Snapshot {
            workspace: old,
            planner,
        })
    } else {
        None
    };
    struct Counter(usize);
    impl Write for Counter {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0 += b.len();
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut size = Counter(0);
    serde_json::to_writer(&mut size, &before).map_err(err)?;
    if size.0 > 110 * MB {
        return Err("Recovery snapshot too large.".into());
    }
    let tx = encode(&Transaction {
        digest: hash(&bytes),
        before,
        planner: &prepared.planner,
    })?;
    drop(next);
    if tx.len() > 180 * MB {
        return Err("Recovery data too large.".into());
    }
    for (name, data) in &prepared.media {
        let path = root.join(name);
        let dir = path.parent().unwrap();
        if crate::platform::is_link(dir)
            || crate::platform::is_link(dir.parent().unwrap())
            || crate::platform::is_link(&path)
        {
            return Err("Refusing symbolic link in workspace.".into());
        }
        crate::data::private_dir(dir).map_err(err)?;
        if path.try_exists().map_err(err)? {
            if load(&path, 25 * MB)? != *data {
                return Err("Existing media conflicts with backup.".into());
            }
        } else {
            atomic(&path, data)?
        }
    }
    if store.native {
        atomic(&store.backup(), current.as_ref().unwrap())?
    }
    atomic(&root.join(PENDING), &tx)?;
    drop(tx);
    drop(current);
    atomic(&store.path, &bytes)?;
    drop(bytes);
    finish(root)
}
