// Only generated, content-addressed paths are ever written to disk.
use crate::{
    notes::files,
    store::{atomic, checked, Result, Store},
    Planner,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
#[cfg(test)]
use std::fs::File;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};
const MB: usize = 1024 * 1024;
const TOTAL: usize = 512 * MB;
const WORK: &str = "workspace-v1.json";
const PLAN: &str = "planner-v1.json";
const UNDO: &str = "before-import-v1.json";
const PENDING: &str = "pending-import-v1.json";
type Files = BTreeMap<String, Vec<u8>>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn encode(x: &impl serde::Serialize) -> Result<Vec<u8>> {
    serde_json::to_vec(x).map_err(err)
}
fn read(mut r: impl Read, max: usize) -> Result<Vec<u8>> {
    let mut b = vec![];
    (&mut r)
        .take(max as u64 + 1)
        .read_to_end(&mut b)
        .map_err(err)?;
    if b.len() > max {
        return Err("Backup exceeds the size limit.".into());
    }
    Ok(b)
}
fn load(p: &Path, max: usize) -> Result<Vec<u8>> {
    if p.is_symlink() || !p.is_file() {
        return Err(format!("Missing or unsupported file — {}", p.display()));
    }
    crate::data::bounded(p, max).map_err(err)
}
fn limit(n: &str) -> usize {
    match n {
        WORK | PLAN | "app-data.json" => 50 * MB,
        "manifest.json" => 4 * MB,
        _ => 25 * MB,
    }
}
pub(crate) fn capacity(v: &Value, size: usize, previous: Option<(&Value, usize)>) -> Result<()> {
    let count = |d: &Value| d["items"].as_array().map_or(0, Vec::len);
    if count(v) > 5000 && !previous.is_some_and(|(old, _)| count(v) < count(old)) {
        return Err("Backup limit reached. Reduce tasks below 5,001 before adding more.".into());
    }
    if size > limit(WORK) && !previous.is_some_and(|(_, old)| size < old) {
        return Err("Workspace exceeds the 50 MiB backup limit. Reduce stored data first.".into());
    }
    Ok(())
}
pub(crate) fn validate(v: &Value) -> Result<()> {
    let b = encode(v)?;
    capacity(v, b.len(), None)?;
    checked(&b)?;
    for k in [
        "settings",
        "startingBalances",
        "goldBalance",
        "expandedSubtasks",
    ] {
        if !v[k].is_null() && !v[k].is_object() {
            return Err(format!("Invalid {k}"));
        }
    }

    crate::cycles::schedule(&v["settings"])?;
    crate::notes::validate_backup(v)
}
enum MediaMode {
    Export,
    Restore,
    Strip,
}
// The export rewrites legacy links only in its private copy. JSON strips all media.
fn links(
    v: &mut Value,
    root: &Path,
    mut map: impl FnMut(&str, &str, &str, PathBuf) -> Result<String>,
    mode: MediaMode,
) -> Result<()> {
    let strip = matches!(mode, MediaMode::Strip);
    for (key, base, section) in SOURCES {
        let Some(rows) = v.get_mut(key).and_then(Value::as_array_mut) else {
            continue;
        };
        for row in rows {
            let owner = row["id"].as_str().unwrap_or("").to_owned();
            if !row["attachments"].is_null() {
                let links = row["attachments"]
                    .as_array_mut()
                    .ok_or("Invalid attachment list")?;
                if strip {
                    links.clear()
                } else {
                    for a in links {
                        let id = files::id(a["id"].as_str().unwrap_or(""))?;
                        let ext = files::extension(Path::new(a["name"].as_str().unwrap_or("")))?;
                        let path =
                            files::attachment_path(&root.join(base), a, Some(&owner), section)?;
                        let storage = a["nativeBlob"].as_str().unwrap_or(id);
                        let new = map(&format!("{base}/files"), storage, &ext, path)?;
                        if matches!(mode, MediaMode::Export) {
                            // Rebuild portable references after edits, removals or reordering.
                            a.as_object_mut()
                                .ok_or("Invalid attachment")?
                                .remove("nativeBlob");
                            a["id"] = json!(new);
                        }
                        a["nativeFile"] = json!(true);
                    }
                }
            }
            if key == "notes" {
                if let Some(runs) = row.get_mut("nativeDoc").and_then(Value::as_array_mut) {
                    for run in runs {
                        if let Some(id) = run[2]["image"].as_str().filter(|s| !s.is_empty()) {
                            files::id(id)?;
                            let dir = "notes-v1/images";
                            let new = if strip {
                                String::new()
                            } else {
                                map(dir, id, "png", root.join(dir).join(format!("{id}.png")))?
                            };
                            run[2]["image"] = json!(new);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
// Beta 9 assigned the same digest ID to every copy, even within one record.
// Only split repeated, content-addressed references. The archive reader still
// checks the manifest, each referenced file and its digest before review.
fn split_shared_attachments(data: &mut Value) -> Result<()> {
    for (key, _, _) in SOURCES {
        let Some(rows) = data.get_mut(key).and_then(Value::as_array_mut) else {
            continue;
        };
        for row in rows {
            let Some(items) = row.get_mut("attachments").and_then(Value::as_array_mut) else {
                continue;
            };
            let mut seen = BTreeSet::new();
            for (index, item) in items.iter_mut().enumerate() {
                let id = item["id"].as_str().unwrap_or("").to_owned();
                if let Some(blob) = item.get("nativeBlob") {
                    let blob = files::blob_id(blob.as_str().unwrap_or(""))?;
                    if item["nativeFile"] != true || id != format!("{blob}_{index}") {
                        return Err("Invalid shared attachment reference.".into());
                    }
                }
                if seen.insert(id.clone()) {
                    continue;
                }
                if item["nativeFile"] != true || item.get("nativeBlob").is_some() {
                    return Err("Duplicate attachment identifier.".into());
                }
                files::blob_id(&id)?;
                item["nativeBlob"] = json!(id);
                item["id"] = json!(format!("{id}_{index}"));
            }
        }
    }
    Ok(())
}
fn collect(root: &Path, mut v: Value, planner: Option<&Planner>) -> Result<Files> {
    // Only transport current notes. Undo remains on the originating computer.
    if let Some(map) = v.as_object_mut() {
        map.remove("nativePreviousNotes");
        map.remove("nativeNoteVersions");
        map.remove("nativeImportToken");
    }
    if let Some(notes) = v["notes"].as_array_mut() {
        for note in notes {
            if let Some(map) = note.as_object_mut() {
                map.remove("originalContent");
            }
        }
    }
    validate(&v)?;
    let mut out = Files::new();
    let mut total = 0;
    if let Some(p) = planner {
        out.insert(PLAN.into(), encode(p)?);
    }
    links(
        &mut v,
        root,
        |dir, _, ext, path| {
            if crate::platform::is_link(&root.join(dir))
                || crate::platform::is_link(root.join(dir).parent().unwrap())
            {
                return Err("Unsupported linked media folder.".into());
            }
            let data = load(&path, 25 * MB)?;
            let id = format!("b{}", hash(&data));
            let name = format!("{dir}/{id}.{ext}");
            if !out.contains_key(&name) {
                total += data.len();
                if total > TOTAL || out.len() >= 9998 {
                    return Err("Too much media for a single backup.".into());
                }
                out.insert(name, data);
            }
            Ok(id)
        },
        if planner.is_none() {
            MediaMode::Strip
        } else {
            MediaMode::Export
        },
    )?;
    split_shared_attachments(&mut v)?;
    out.insert(WORK.into(), encode(&v)?);
    if planner.is_some() {
        let sums: BTreeMap<_, _> = out.iter().map(|(k, b)| (k, hash(b))).collect();
        out.insert(
            "manifest.json".into(),
            encode(&json!({"format":"eso-native-1","sha256":sums}))?,
        );
    }
    if out.iter().any(|(k, b)| b.len() > limit(k))
        || out.values().map(Vec::len).sum::<usize>() > TOTAL
    {
        return Err("Backup too large.".into());
    }
    Ok(out)
}
fn outside_workspace(root: &Path, dest: &Path) -> bool {
    let (Ok(root), Some(parent)) = (
        root.canonicalize(),
        dest.parent().and_then(|p| p.canonicalize().ok()),
    ) else {
        return false;
    };
    #[cfg(windows)]
    let (root, parent) = (
        PathBuf::from(root.to_string_lossy().to_lowercase()),
        PathBuf::from(parent.to_string_lossy().to_lowercase()),
    );
    !parent.starts_with(root)
}
mod protected;
fn write_zip(w: impl Write + std::io::Seek, out: Files) -> Result<()> {
    let mut z = ZipWriter::new(w);
    for (k, b) in out {
        z.start_file(
            k,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
        )
        .map_err(err)?;
        z.write_all(&b).map_err(err)?;
    }
    z.finish().map_err(err)?;
    Ok(())
}
#[cfg(test)]
pub fn export(root: &Path, dest: &Path, v: Value, planner: Option<&Planner>) -> Result<()> {
    export_full(root, dest, v, planner, None)
}
fn export_full(
    root: &Path,
    dest: &Path,
    v: Value,
    planner: Option<&Planner>,
    password: Option<&str>,
) -> Result<()> {
    if password.is_some() && planner.is_none() {
        return Err("Encryption requires a full backup.".into());
    }
    let out = collect(root, v, planner)?;
    publish_export(dest, out, password)
}
fn publish_export(dest: &Path, out: Files, password: Option<&str>) -> Result<()> {
    let full = out.contains_key(PLAN);
    #[cfg(not(test))]
    if !full || password.is_none() {
        return Err("A protected full backup is required.".into());
    }
    let (tmp, mut f) = crate::data::temporary(dest).map_err(err)?;
    let result = (|| -> Result<()> {
        if full {
            if let Some(password) = password {
                let mut zip = std::io::Cursor::new(Vec::new());
                write_zip(&mut zip, out)?;
                protected::write(&mut f, password, zip.into_inner())?;
            } else {
                write_zip(&mut f, out)?;
            }
        } else {
            f.write_all(&out[WORK]).map_err(err)?
        }
        f.sync_all().map_err(err)?;
        drop(f);
        if full {
            // The reserved temporary path ends in .tmp, so specify the format.
            read_backup(&tmp, false, password, true)
                .map_err(|e| format!("Backup verification failed. {e}"))?;
        }
        crate::platform::publish(&tmp, dest, false)
            .map_err(|e| format!("Could not publish backup. Choose a new filename. {e}"))?;
        Ok(())
    })();
    let _ = fs::remove_file(tmp);
    result
}
// Port version 1 Tauri exports in memory. Never extract user-provided paths.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyManifest {
    format: String,
    format_version: u32,
    data_schema_version: u32,
    files: Vec<LegacyFile>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyFile {
    path: String,
    size: u64,
    sha256: String,
}

fn legacy(manifest: Value, mut input: Files) -> Result<Files> {
    let m: LegacyManifest = serde_json::from_value(manifest).map_err(err)?;
    if m.format != "eso-command-center-backup"
        || m.format_version != 1
        || m.data_schema_version != 1
        || m.files.len() != input.len()
    {
        return Err("Unsupported older backup or missing files.".into());
    }
    let mut seen = BTreeSet::new();
    for f in m.files {
        let b = input
            .get(&f.path)
            .ok_or("A file is missing from this backup.")?;
        if !seen.insert(f.path) || f.size != b.len() as u64 || f.sha256 != hash(b) {
            return Err("Backup integrity check failed.".into());
        }
    }
    let mut v = checked(&input.remove("app-data.json").ok_or("Missing older data.")?)?;
    let mut output = Files::new();
    for (key, section, base) in [
        ("notes", "notes", "notes-v1"),
        ("playerTests", "testing-journal", "journal-v1"),
        ("companionTests", "testing-journal", "journal-v1"),
    ] {
        let Some(rows) = v.get_mut(key).and_then(Value::as_array_mut) else {
            continue;
        };
        for row in rows {
            if row["attachments"].is_null() {
                continue;
            }
            let owner = files::id(row["id"].as_str().unwrap_or(""))?.to_owned();
            for a in row["attachments"]
                .as_array_mut()
                .ok_or("Invalid older attachments.")?
            {
                let id = files::id(a["id"].as_str().unwrap_or(""))?;
                let ext = files::extension(Path::new(a["name"].as_str().unwrap_or("")))?;
                let b = input
                    .remove(&format!("attachments/{section}/{owner}/{id}.{ext}"))
                    .ok_or("Missing or duplicate older attachment.")?;
                if b.is_empty() || a["size"].as_u64() != Some(b.len() as u64) {
                    return Err("Attachment size differs from older metadata.".into());
                }
                let id = format!("b{}", hash(&b));
                output.insert(format!("{base}/files/{id}.{ext}"), b);
                a["id"] = json!(id);
                a["nativeFile"] = json!(true);
            }
        }
    }
    if !input.is_empty() {
        return Err("Unexpected older archive entries.".into());
    }
    output.insert("app-data.json".into(), encode(&v)?);
    Ok(output)
}

// Reject unknown paths before decompressing entry bodies. Only generated
// names are accepted, never user-visible filenames or OS-specific paths.
fn allowed_entry(name: &str) -> bool {
    if matches!(name, WORK | PLAN | "manifest.json" | "app-data.json") {
        return true;
    }
    let parts: Vec<_> = name.split('/').collect();
    let (filename, native, inline) = match parts.as_slice() {
        ["notes-v1" | "journal-v1", "files", file] => (file, true, false),
        ["notes-v1", "images", file] => (file, true, true),
        ["attachments", "notes" | "testing-journal", owner, file] if files::id(owner).is_ok() => {
            (file, false, false)
        }
        _ => return false,
    };
    let Some((id, ext)) = filename.rsplit_once('.') else {
        return false;
    };
    files::EXT.contains(&ext)
        && (!inline || ext == "png")
        && if native {
            files::blob_id(id).is_ok()
        } else {
            files::id(id).is_ok()
        }
}

fn archive(p: &Path) -> Result<Files> {
    if !p.is_file() || p.is_symlink() {
        return Err("Select a regular ZIP file.".into());
    }
    let f = crate::platform::reader(p).map_err(err)?;
    if !f.metadata().map_err(err)?.is_file() {
        return Err("Select a regular ZIP file.".into());
    }
    if f.metadata().map_err(err)?.len() > 530 * MB as u64 {
        return Err("Archive too large.".into());
    }
    parse_archive(f)
}
fn parse_archive(f: impl Read + std::io::Seek) -> Result<Files> {
    let mut z = ZipArchive::new(f).map_err(err)?;
    if z.len() > 10000 || z.offset() != 0 {
        return Err("Unsupported archive.".into());
    }
    let mut out = Files::new();
    let mut remaining = TOTAL;
    let mut folded = BTreeSet::new();
    let mut central = z.central_directory_start();
    for i in 0..z.len() {
        let f = z.by_index(i).map_err(err)?;
        let key = f.name().map_err(err)?.into_owned();
        if f.central_header_start() != central {
            return Err(
                "Unexpected ZIP structure. Select the original backup without repacking it.".into(),
            );
        }
        if f.encrypted()
            || f.is_symlink()
            || key.len() > 256
            || key.contains("..")
            || key.starts_with('/')
            || key.contains('\\')
        {
            return Err("Unsupported or unsafe ZIP entry. Select the original backup.".into());
        }
        if !f.is_file() {
            return Err(
                "Unexpected folder in ZIP. Select the original backup without repacking it.".into(),
            );
        }
        if !folded.insert(key.to_ascii_lowercase()) {
            return Err("Duplicate ZIP entry. Select an unmodified backup.".into());
        }
        if !allowed_entry(&key) {
            return Err("Unexpected file in ZIP. Choose the original backup, not an application download or repacked folder.".into());
        }
        central += 46
            + f.name_raw().len() as u64
            + f.extra_data().unwrap_or_default().len() as u64
            + f.comment_raw().len() as u64;
        let max = remaining.min(limit(&key));
        let size = f.size();
        if size > max as u64 {
            return Err("Backup size limit exceeded.".into());
        }
        let b = read(f, size as usize)?;
        if b.len() as u64 != size {
            return Err("Incomplete ZIP entry.".into());
        }
        remaining -= b.len();
        out.insert(key, b);
    }
    let manifest: Value = serde_json::from_slice(
        &out.remove("manifest.json")
            .ok_or("Missing backup manifest.")?,
    )
    .map_err(err)?;
    if manifest["format"] == "eso-command-center-backup" {
        return legacy(manifest, out);
    }
    let sums: BTreeMap<_, _> = out.iter().map(|(k, b)| (k, hash(b))).collect();
    if out.contains_key("app-data.json") {
        return Err("Unexpected entry in this backup.".into());
    }
    if manifest != json!({"format":"eso-native-1","sha256":sums}) {
        return Err("Backup integrity check failed.".into());
    }
    Ok(out)
}
#[derive(Debug)]
pub struct Prepared {
    pub data: Value,
    pub planner: Option<Planner>,
    pub media: Files,
    pub undo: bool,
    pub reset: bool,
    pub source: String,
}
// Some messaging clients rename protected exports to .bin. Only the
// header selects the password prompt. protected::open still verifies the file.
fn needs_password(p: &Path) -> Result<bool> {
    let ext = p.extension().unwrap_or_default();
    if ext.eq_ignore_ascii_case("eccbackup") {
        return Ok(true);
    }
    if !ext.eq_ignore_ascii_case("bin") {
        return Ok(false);
    }
    let mut f = crate::platform::reader(p).map_err(err)?;
    let mut header = [0; 8];
    if !f.metadata().map_err(err)?.is_file()
        || f.read_exact(&mut header).is_err()
        || &header != protected::MAGIC
    {
        return Err(
            "This .bin file is not a recognized protected backup. Choose the original export."
                .into(),
        );
    }
    Ok(true)
}

fn archive_workspace(bytes: &[u8]) -> Result<Value> {
    let mut data = crate::data::parse(bytes)?;
    split_shared_attachments(&mut data)?;
    // read_backup validates the normalized workspace before resolving media.
    Ok(data)
}
pub fn prepare(p: &Path, undo: bool) -> Result<Prepared> {
    prepare_inner(p, undo, None)
}
fn prepare_inner(p: &Path, undo: bool, password: Option<&str>) -> Result<Prepared> {
    read_backup(
        p,
        undo,
        password,
        p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")),
    )
}
fn read_backup(
    p: &Path,
    undo: bool,
    password: Option<&str>,
    archive_input: bool,
) -> Result<Prepared> {
    let mut media = Files::new();
    let mut tauri = false;
    let (mut data, planner) = if undo {
        #[derive(serde::Deserialize)]
        struct Recovery {
            workspace: Value,
            planner: Planner,
        }
        let snapshot: Recovery = serde_json::from_slice(&load(p, 110 * MB)?).map_err(err)?;
        (snapshot.workspace, Some(snapshot.planner))
    } else if password.is_some() || archive_input {
        media = if let Some(pass) = password {
            let zip = protected::open(load(p, protected::FILE_LIMIT)?, pass)?;
            parse_archive(std::io::Cursor::new(zip.as_slice()))?
        } else {
            archive(p)?
        };
        if let Some(bytes) = media.remove("app-data.json") {
            tauri = true;
            (archive_workspace(&bytes)?, None)
        } else {
            let v = archive_workspace(&media.remove(WORK).ok_or("Missing workspace.")?)?;
            let planner = serde_json::from_slice(&media.remove(PLAN).ok_or("Missing checklist.")?)
                .map_err(err)?;
            (v, Some(planner))
        }
    } else {
        (checked(&load(p, 50 * MB)?)?, None)
    };
    if !undo {
        if let Some(map) = data.as_object_mut() {
            map.remove("nativePreviousNotes");
            map.remove("nativeNoteVersions");
        }
    }
    validate(&data)?;
    if !undo {
        let mut used = BTreeSet::new();
        links(
            &mut data,
            Path::new(""),
            |dir, id, ext, _| {
                let name = format!("{dir}/{id}.{ext}");
                let b = media.get(&name).ok_or("Backup is missing a linked file.")?;
                if !used.contains(&name) && id != format!("b{}", hash(b)) {
                    return Err("Invalid media identifier.".into());
                }
                used.insert(name);
                Ok(id.to_owned())
            },
            if planner.is_none() && !tauri {
                MediaMode::Strip
            } else {
                MediaMode::Restore
            },
        )?;
        if used.len() != media.len() {
            return Err("Unexpected file in backup.".into());
        }
    }
    Ok(Prepared {
        data,
        planner,
        media,
        undo,
        reset: false,
        source: if tauri {
            format!("ZIP backup  •  {}", p.display())
        } else {
            p.display().to_string()
        },
    })
}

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
const SOURCES: [(&str, &str, &str); 3] = [
    ("notes", "notes-v1", "notes"),
    ("playerTests", "journal-v1", "testing-journal"),
    ("companionTests", "journal-v1", "testing-journal"),
];
pub(crate) fn linked_count(v: &Value) -> usize {
    SOURCES
        .iter()
        .map(|(k, _, _)| {
            crate::companions::rows(v, k)
                .iter()
                .flat_map(|row| crate::companions::rows(row, "attachments"))
                .filter(|a| a["nativeFile"] != true)
                .count()
        })
        .sum()
}
// This is a local file copy only. No import, reset or source deletion.
fn copy_linked(
    store: &mut Store,
    r: &mut crate::Reference,
    read_source: impl Fn(&Path) -> Result<Vec<u8>>,
) -> Result<usize> {
    let root = store.path.parent().ok_or("Missing workspace")?;
    let mut next = r.data.clone();
    let mut count = 0;
    for (k, folder, section) in SOURCES {
        let Some(records) = next.get_mut(k).and_then(Value::as_array_mut) else {
            continue;
        };
        let base = root.join(folder);
        let dir = base.join("files");
        for row in records {
            let owner = row["id"].as_str().unwrap_or_default().to_owned();
            let Some(attachments) = row.get_mut("attachments").and_then(Value::as_array_mut) else {
                continue;
            };
            for a in attachments.iter_mut().filter(|v| v["nativeFile"] != true) {
                let source = files::attachment_path(&base, a, Some(&owner), section)?;
                let bytes = read_source(&source)?;
                let id = format!(
                    "att_{}",
                    hash(&encode(&(&owner, section, &a["id"], hash(&bytes)))?)
                );
                let dest = dir.join(format!("{id}.{}", files::extension(&source)?));
                if crate::platform::is_link(&base)
                    || crate::platform::is_link(&dir)
                    || crate::platform::is_link(&dest)
                {
                    return Err("Unexpected destination. No records changed.".into());
                }
                crate::data::private_dir(&dir).map_err(err)?;
                if !dest.try_exists().map_err(err)? {
                    atomic(&dest, &bytes)?;
                }
                if load(&dest, 25 * MB)? != bytes {
                    return Err("File verification failed.".into());
                }
                a["id"] = json!(id);
                a["nativeFile"] = json!(true);
                a["size"] = json!(bytes.len());
                count += 1;
            }
        }
    }
    if count > 0 {
        store.commit(r, next)?;
    }
    Ok(count)
}
// Only known recovery snapshots. Never traverse media or remove user-selected exports.
fn clear_history(store: &Store, reference: &mut crate::Reference) -> Result<()> {
    if !store.native || store.blocked {
        return Err("Workspace is read-only".into());
    }
    let _guard = store.lock()?;
    let root = store.path.parent().ok_or("No workspace")?;
    if root.join(PENDING).try_exists().map_err(err)?
        || checked(&load(&store.path, 100 * MB)?)? != reference.data
    {
        return Err("Workspace changed. Reopen the app first.".into());
    }
    let dir = root.join("notes-v1");
    if crate::platform::is_link(&dir) {
        return Err("Unexpected notebook folder".into());
    }
    let files = [
        store.backup(),
        root.join(UNDO),
        dir.join("before-phase8c.json"),
    ];
    for p in &files {
        if crate::platform::is_link(&p) || p.try_exists().map_err(err)? && !p.is_file() {
            return Err("Unexpected recovery file".into());
        }
    }
    let mut next = reference.data.clone();
    if let Some(m) = next.as_object_mut() {
        m.remove("nativePreviousNotes");
        m.remove("nativeNoteVersions");
    }
    if let Some(notes) = next["notes"].as_array_mut() {
        for n in notes {
            if let Some(m) = n.as_object_mut() {
                m.remove("originalContent");
            }
        }
    }
    if next != reference.data {
        let bytes = encode(&next)?;
        checked(&bytes)?;
        atomic(&store.path, &bytes)?;
        reference.data = next;
    }
    for p in files {
        if p.try_exists().map_err(err)? {
            fs::remove_file(p).map_err(err)?
        }
    }
    crate::platform::sync_dir(root).map_err(err)
}
pub fn usage(root: &Path) -> Result<(u64, usize)> {
    fn walk(p: &Path, depth: usize) -> Result<(u64, usize)> {
        let mut bytes = 0;
        let mut files = 0;
        if depth > 12 {
            return Err("Unexpected directory depth.".into());
        }
        for e in fs::read_dir(p).map_err(err)? {
            let e = e.map_err(err)?;
            let kind = e.file_type().map_err(err)?;
            if kind.is_file() {
                bytes += e.metadata().map_err(err)?.len();
                files += 1
            } else if kind.is_dir() {
                let (b, n) = walk(&e.path(), depth + 1)?;
                bytes += b;
                files += n
            }
        }
        Ok((bytes, files))
    }
    walk(root, 0)
}

use crate::{App, Msg};
use iced::Task;
#[derive(Clone, Debug)]
pub enum Action {
    Protect,
    Unlock(std::path::PathBuf),
    Enter(bool, Secret),
    Submit,
    CopyLinked,
    ReviewHistory,
    ClearHistory,
    Reset,
    Export(Secret),
    Import,
    Undo,
    Storage,
    Ready(std::result::Result<Option<Arc<Prepared>>, String>),
    Report(String),
    Cancel,
    Confirm,
}
#[derive(Clone, Default)]
pub struct Secret(pub zeroize::Zeroizing<String>);
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[private]")
    }
}
pub enum Prompt {
    Create,
    Open(std::path::PathBuf),
}
#[derive(Default)]
pub struct State {
    pub prompt: Option<Prompt>,
    pub password: Secret,
    pub repeat: Secret,
    pub reviewing_history: bool,
    pub pending: Option<Arc<Prepared>>,
    pub busy: bool,
    pub status: String,
}
impl App {
    pub fn undo_path(&self) -> PathBuf {
        self.store.path.with_file_name(UNDO)
    }
    pub fn backup_update(&mut self, a: Action) -> Task<Msg> {
        use Action::*;
        let welcome = self.setup.as_ref().is_some_and(|w| w.step == 0) && !self.store.native;
        if !welcome && (self.page != 13 || self.setup.is_some() || self.prefs.is_some()) {
            return Task::none();
        }
        if self.backups.busy && !matches!(a, Ready(_) | Report(_) | Unlock(_)) {
            return Task::none();
        }
        if self.backups.pending.is_some() && !matches!(a, Cancel | Confirm) {
            return Task::none();
        }
        let root = self.store.path.parent().unwrap_or(Path::new("")).to_owned();
        let report = |s| Msg::Backup(Report(s));
        if self.backups.reviewing_history && !matches!(a, Cancel | ClearHistory) {
            return Task::none();
        }
        let a = if self.backups.prompt.is_some() {
            match a {
                Enter(repeat, secret) => {
                    if repeat {
                        self.backups.repeat = secret
                    } else {
                        self.backups.password = secret
                    }
                    self.backups.status.clear();
                    return Task::none();
                }
                Cancel => Cancel,
                Submit => {
                    let pass = &self.backups.password.0;
                    let creating = matches!(self.backups.prompt, Some(Prompt::Create));
                    if pass.len() > 1024
                        || pass.is_empty()
                        || (creating && pass.trim().chars().count() < 12)
                    {
                        self.backups.status =
                            "Use at least 12 characters and at most 1,024 bytes.".into();
                        return Task::none();
                    }
                    if creating && pass != &self.backups.repeat.0 {
                        self.backups.status = "Passwords do not match.".into();
                        return Task::none();
                    }
                    self.backups.repeat = Secret::default();
                    let pass = std::mem::take(&mut self.backups.password);
                    if let Some(Prompt::Open(path)) = self.backups.prompt.take() {
                        self.backups.busy = true;
                        self.backups.status = "Unlocking and checking backup…".into();
                        return Task::perform(
                            async move {
                                prepare_inner(&path, false, Some(pass.0.as_str()))
                                    .map(|v| Some(Arc::new(v)))
                            },
                            |r| Msg::Backup(Ready(r)),
                        );
                    }
                    Export(pass)
                }
                _ => return Task::none(),
            }
        } else {
            a
        };
        match a {
            Enter(..) | Submit => return Task::none(),
            Protect if self.store.native && !self.store.blocked => {
                self.backups.prompt = Some(Prompt::Create);
                self.backups.status.clear();
            }
            Protect => return Task::none(),
            Unlock(p) => {
                self.backups.busy = false;
                self.backups.status.clear();
                self.backups.prompt = Some(Prompt::Open(p));
            }
            CopyLinked => {
                if !self.store.native || self.store.blocked {
                    return Task::none();
                }
                self.backups.status=match copy_linked(&mut self.store,&mut self.reference,|p|crate::data::bounded(p,25*MB).map_err(err)){
                    Ok(n)=>format!("Copied and verified {n} attachments. Originals are unchanged. Create a new protected backup for safekeeping."),
                    Err(e)=>format!("Copy stopped. Keep the original folder. {e}")
                };
            }
            ReviewHistory if self.store.native => {
                self.backups.reviewing_history = true;
                self.backups.status.clear();
            }
            ClearHistory if self.backups.reviewing_history && self.store.native => {
                self.backups.reviewing_history = false;
                self.backups.status = match clear_history(&self.store, &mut self.reference) {
                    Ok(()) => {
                        "Cleared local recovery history. Current notes and media are unchanged."
                            .into()
                    }
                    Err(e) => format!("Cleanup stopped. Some copies may remain. {e}"),
                }
            }
            ReviewHistory | ClearHistory => return Task::none(),
            Reset => {
                if self.store.native {
                    self.backups.pending = Some(Arc::new(Prepared {
                        data: crate::setup::fresh(),
                        planner: None,
                        media: Files::new(),
                        undo: false,
                        reset: true,
                        source: "Fresh native workspace".into(),
                    }));
                }
            }
            Report(s) => {
                self.backups.busy = false;
                self.backups.status = s;
            }
            Ready(r) => {
                self.backups.busy = false;
                self.backups.status.clear();
                match r {
                    Ok(p) => self.backups.pending = p,
                    Err(e) => self.backups.status = format!("Import stopped. {e}"),
                }
            }
            Cancel => {
                self.backups = State::default();
            }
            Confirm => {
                if let Some(p) = self.backups.pending.take() {
                    match install(&self.store, &self.reference.data, &self.planner, &p) {
                        Ok(()) => {
                            let width = self.window_width;
                            *self = App::default();
                            self.window_width = width;
                            self.page = if welcome { 0 } else { 13 };
                            self.backups.status=if p.reset{"Workspace reset. Use Undo last import or reset to recover your records."}else if p.undo{"Previous workspace and checklist restored."}else{"Import complete. Open the Dashboard to review your data."}.into();
                        }
                        Err(e) => {
                            self.backups.status = format!("Import stopped. {e}");
                            if root.join(PENDING).exists() {
                                self.store.blocked = true;
                                self.store.native = false;
                                self.path = None;
                                self.store.notice =
                                    "Restart to complete recovery before editing.".into();
                            }
                        }
                    }
                }
            }
            Storage => {
                self.backups.busy = true;
                self.backups.status = "Measuring storage…".into();
                return Task::perform(
                    async move {
                        match usage(&root){Ok((b,n))=>format!("Native folder including recovery files    •    {:.2} MiB    •    {n} files",b as f64/MB as f64),Err(e)=>e}
                    },
                    report,
                );
            }
            Export(pass) => {
                let ext = "eccbackup";
                if !self.store.native || self.store.blocked {
                    return Task::none();
                }
                if self.path.is_none() {
                    self.backups.status =
                        "Resolve the locked checklist before exporting a full backup.".into();
                    return Task::none();
                }
                let data = self.reference.data.clone();
                let planner = self.planner.clone();
                self.backups.busy = true;
                self.backups.status = "Choose a new file for your backup…".into();
                return Task::perform(
                    async move {
                        let Some(file) = rfd::AsyncFileDialog::new()
                            .set_file_name(format!(
                                "ESO-Native-{}.{}",
                                chrono::Utc::now().format("%Y%m%d-%H%M%S"),
                                ext
                            ))
                            .add_filter("Backup", &[ext])
                            .save_file()
                            .await
                        else {
                            return String::new();
                        };
                        let mut path = file.path().to_owned();
                        if path.extension().is_none() {
                            path.set_extension(ext);
                        }
                        if !path
                            .extension()
                            .is_some_and(|s| s.eq_ignore_ascii_case(ext))
                        {
                            return format!("Choose a .{ext} filename.");
                        }
                        if !outside_workspace(&root, &path) {
                            return "Choose an existing folder outside the native workspace."
                                .into();
                        }
                        match export_full(&root, &path, data, Some(&planner), Some(pass.0.as_str()))
                        {
                            Ok(()) => format!("Saved {}", path.display()),
                            Err(e) => format!("Backup stopped. {e}"),
                        }
                    },
                    report,
                );
            }
            Import | Undo => {
                self.backups.busy = true;
                self.backups.status = "Checking backup…".into();
                let undo = matches!(a, Undo);
                let previous = self.undo_path();
                return Task::perform(
                    async move {
                        let p = if undo {
                            previous
                        } else {
                            let Some(f) = rfd::AsyncFileDialog::new()
                                .add_filter(
                                    "Backup or workspace JSON",
                                    &["zip", "eccbackup", "bin", "json"],
                                )
                                .pick_file()
                                .await
                            else {
                                return Ready(Ok(None));
                            };
                            f.path().to_owned()
                        };
                        if !undo {
                            match needs_password(&p) {
                                Ok(true) => return Unlock(p),
                                Ok(false) => {}
                                Err(e) => return Ready(Err(e)),
                            }
                        }
                        Ready(prepare(&p, undo).map(|p| Some(Arc::new(p))))
                    },
                    Msg::Backup,
                );
            }
        }
        iced::widget::scrollable::snap_to(
            iced::widget::scrollable::Id::new("main"),
            iced::widget::scrollable::RelativeOffset::START,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Entry, Reference};
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let p = crate::test_support::temp_dir("eso14");
            Self(p)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn sample(root: &Path) -> Value {
        let mut v = crate::setup::fresh();
        let file = json!({"name":"Test.LOG","id":"att_1","nativeFile":true,"caption":"Keep"});
        for d in ["journal-v1/files", "notes-v1/files", "notes-v1/images"] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        fs::write(root.join("journal-v1/files/att_1.log"), b"damage").unwrap();
        fs::write(root.join("notes-v1/files/att_1.log"), b"guide").unwrap();
        fs::write(root.join("notes-v1/images/i123.png"), crate::ICON).unwrap();
        v["playerTests"] = json!([{"id":"p","attachments":[file]}]);
        v["companionTests"] = json!([{"id":"c","attachments":[file]}]);
        v["notes"] = json!([{"id":"n","title":"Test","nativeDoc":[["\n",{"bold":false,"italic":false,"underline":false,"strike":false,"size":17,"color":0,"font":0,"link":""},{"image":"i123","kind":0,"align":0,"gap":0,"indent":0}]],"attachments":[file]}]);
        v
    }
    fn start(p: &Path) -> (Store, Reference) {
        let mut r = Reference {
            data: Value::Null,
            origin: String::new(),
            warning: String::new(),
        };
        let mut s = Store::open(p.join(WORK), &mut r);
        s.start(&mut r, crate::setup::fresh()).unwrap();
        (s, r)
    }
    #[test]
    fn tauri_archive_migration() {
        let dir = Temp::new();
        let path = dir.0.join("tauri.zip");
        let mut input = Files::new();
        let mut v = crate::setup::fresh();
        for (key, folder) in [
            ("notes", "notes"),
            ("playerTests", "testing-journal"),
            ("companionTests", "testing-journal"),
        ] {
            let b = key.as_bytes().to_vec();
            v[key] = json!([{"id":key,"title":"Keep","attachments":[{"id":"old","name":"Parse.LOG","size":b.len(),"caption":"Results"}]}]);
            input.insert(format!("attachments/{folder}/{key}/old.log"), b);
        }
        v["settings"]["showBottomNavigation"] = json!(true);
        input.insert("app-data.json".into(), encode(&v).unwrap());
        let entries = input
            .iter()
            .map(|(path, b)| json!({"path":path,"size":b.len(),"sha256":hash(b)}))
            .collect::<Vec<_>>();
        let mut manifest = json!({"format":"eso-command-center-backup","format_version":1,"data_schema_version":1,"files":entries});
        for valid in [true, false] {
            if !valid {
                manifest["files"][1]["sha256"] = json!("0".repeat(64));
            }
            let mut z = ZipWriter::new(File::create(&path).unwrap());
            let opts =
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            z.start_file("manifest.json", opts).unwrap();
            z.write_all(&encode(&manifest).unwrap()).unwrap();
            for (key, b) in &input {
                z.start_file(key, opts).unwrap();
                z.write_all(b).unwrap()
            }
            z.finish().unwrap();
            if !valid {
                assert!(prepare(&path, false).unwrap_err().contains("integrity"));
                break;
            }
            let plan = prepare(&path, false).unwrap();
            assert!(plan.planner.is_none());
            assert_eq!(plan.media.len(), 3);
            let (store, r) = start(&dir.0);
            let planner = Planner {
                tasks: vec![Entry {
                    title: "Keep".into(),
                    done: false,
                }],
            };
            planner.save(&dir.0.join(PLAN)).unwrap();
            install(&store, &r.data, &planner, &plan).unwrap();
            assert_eq!(Planner::load(&dir.0.join(PLAN)).unwrap(), planner);
            let saved = checked(&fs::read(store.path).unwrap()).unwrap();
            for (k, base) in [
                ("notes", "notes-v1"),
                ("playerTests", "journal-v1"),
                ("companionTests", "journal-v1"),
            ] {
                let a = &saved[k][0]["attachments"][0];
                assert_eq!(a["nativeFile"], true);
                assert_eq!(a["caption"], "Results");
                assert_eq!(
                    fs::read_to_string(
                        files::attachment_path(&dir.0.join(base), a, None, "").unwrap()
                    )
                    .unwrap(),
                    k
                );
            }
        }
    }
    #[test]
    fn zip_move_and_undo_after_save() {
        let src = Temp::new();
        let dest = Temp::new();
        let root = &dest.0;
        let p = root.join("moved.zip");
        let v = sample(&src.0);
        let checklist = Planner {
            tasks: vec![Entry {
                title: "Check".into(),
                done: true,
            }],
        };
        export(&src.0, &p, v, Some(&checklist)).unwrap();
        drop(src);
        let pending = prepare(&p, false).unwrap();
        assert_eq!(pending.media.len(), 3);
        let (mut store, mut r) = start(root);
        install(&store, &r.data, &Planner::default(), &pending).unwrap();
        assert_eq!(Planner::load(&root.join(PLAN)).unwrap(), checklist);
        store = Store::open(root.join(WORK), &mut r);
        for (k, d, bytes) in [
            ("notes", "notes-v1", "guide"),
            ("playerTests", "journal-v1", "damage"),
            ("companionTests", "journal-v1", "damage"),
        ] {
            let a = &r.data[k][0]["attachments"][0];
            assert_eq!(
                fs::read_to_string(files::attachment_path(&root.join(d), a, None, "").unwrap())
                    .unwrap(),
                bytes
            );
            assert_eq!(a["caption"], "Keep");
        }
        let img = r.data["notes"][0]["nativeDoc"][0][2]["image"]
            .as_str()
            .unwrap();
        assert_eq!(
            fs::read(root.join(format!("notes-v1/images/{img}.png"))).unwrap(),
            crate::ICON
        );
        let mut edit = r.data.clone();
        edit["settings"]["edited"] = json!(true);
        store.commit(&mut r, edit).unwrap();
        let undo = prepare(&root.join(UNDO), true).unwrap();
        install(&store, &r.data, &checklist, &undo).unwrap();
        assert!(!root.join(UNDO).exists());
        assert_eq!(Planner::load(&root.join(PLAN)).unwrap(), Planner::default());
        assert_eq!(
            checked(&fs::read(root.join(WORK)).unwrap()).unwrap()["notes"],
            json!([])
        );
    }
    #[test]
    fn json_no_media_or_overwrite() {
        let t = Temp::new();
        let p = t.0.join("save.json");
        let v = sample(&t.0);
        export(&t.0, &p, v.clone(), None).unwrap();
        assert!(export(&t.0, &p, crate::setup::fresh(), None).is_err());
        let x = prepare(&p, false).unwrap();
        assert!(x.planner.is_none());
        assert_eq!(x.data["notes"][0]["nativeDoc"][0][2]["image"], "");
        for k in ["notes", "playerTests", "companionTests"] {
            assert_eq!(x.data[k][0]["attachments"], json!([]));
        }
        assert_eq!(v["notes"][0]["attachments"][0]["id"], "att_1");
    }
    #[test]
    fn imported_note_markup_stays_literal() {
        let t = Temp::new();
        let path = t.0.join("literal.zip");
        let mut v = sample(&t.0);
        let title = "<script>example</script> & quoted text";
        v["notes"][0]["title"] = json!(title);
        export(&t.0, &path, v, Some(&Planner::default())).unwrap();
        let prepared = prepare(&path, false).unwrap();
        assert_eq!(prepared.data["notes"][0]["title"], title);
    }
    #[test]
    fn valid_checksums_do_not_authorize_unlinked_files() {
        let t = Temp::new();
        let path = t.0.join("extra.zip");
        let mut out = collect(&t.0, crate::setup::fresh(), Some(&Planner::default())).unwrap();
        out.remove("manifest.json");
        out.insert(
            format!("notes-v1/files/b{}.log", hash(b"placeholder")),
            b"placeholder".to_vec(),
        );
        let sums: BTreeMap<_, _> = out.iter().map(|(k, b)| (k, hash(b))).collect();
        let manifest = json!({"format":"eso-native-1","sha256":sums});
        out.insert("manifest.json".into(), encode(&manifest).unwrap());
        let mut z = ZipWriter::new(File::create(&path).unwrap());
        for (k, b) in out {
            z.start_file(k, SimpleFileOptions::default()).unwrap();
            z.write_all(&b).unwrap();
        }
        z.finish().unwrap();
        assert!(archive(&path).is_ok());
        assert_eq!(
            prepare(&path, false).unwrap_err(),
            "Unexpected file in backup."
        );
        assert!(!t.0.join("notes-v1").exists());
    }
    #[test]
    fn linked_inputs_rejected() {
        #[cfg(unix)]
        {
            let t = Temp::new();
            let real = t.0.join("document.txt");
            let alias = t.0.join("alias.txt");
            fs::write(&real, "example").unwrap();
            std::os::unix::fs::symlink(&real, &alias).unwrap();
            assert!(load(&alias, 1024).is_err());
            assert!(crate::data::bounded(&alias, 1024).is_err());
        }
    }
    #[test]
    fn backup_boundaries() {
        let t = Temp::new();
        let root = t.0.join("workspace");
        assert!(!outside_workspace(&root, &t.0.join("copy.zip")));
        fs::create_dir(&root).unwrap();
        assert!(outside_workspace(&root, &t.0.join("copy.zip")));
        assert!(!outside_workspace(&root, &root.join("copy.zip")));
        assert!(!allowed_entry("attachments/notes/a%20b/media.png"));
        let (a, _) = crate::data::temporary(&root.join("state.json")).unwrap();
        let (b, _) = crate::data::temporary(&root.join("state.json")).unwrap();
        assert_ne!(a, b);
    }
    #[test]
    fn allowed_backup_entries_and_limits() {
        let id = format!("b{}", hash(b"sample"));
        assert!(allowed_entry(&format!("notes-v1/images/{id}.png")));
        assert!(allowed_entry(&format!("journal-v1/files/{id}.txt")));
        assert!(allowed_entry("attachments/notes/n_1/abc.png"));
        for key in [
            "unexpected.sh",
            "notes-v1/files/random.txt",
            "C:/temp/a.txt",
            "attachments/notes/abc/test.exe",
            "attachments/notes/abc/a:stream.txt",
            "notes-v1/images/image.svg",
            "workspace-v1.json/",
        ] {
            assert!(!allowed_entry(key));
        }
        assert!(read(&b"1234"[..], 3).is_err());
        assert_eq!(read(&b"123"[..], 3).unwrap(), b"123");
    }
    #[test]
    fn verification_failure_never_publishes_or_leaves_a_temporary_file() {
        let dst = Temp::new();
        let path = dst.0.join("save.zip");
        let mut files = collect(&dst.0, crate::setup::fresh(), Some(&Planner::default())).unwrap();
        files.insert(WORK.into(), b"incomplete".to_vec());
        let error = publish_export(&path, files, None).unwrap_err();
        assert!(error.contains("verification failed"));
        assert_eq!(fs::read_dir(&dst.0).unwrap().count(), 0);
    }

    #[test]
    fn transferred_file_diagnostics() {
        let tmp = Temp::new();
        let p = tmp.0.join("test.BIN");
        fs::write(&p, b"unrelated").unwrap();
        assert!(needs_password(&p).is_err());
        let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.add_directory("private-folder/", SimpleFileOptions::default())
            .unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        let error = parse_archive(std::io::Cursor::new(bytes)).unwrap_err();
        assert!(error.contains("Unexpected folder"));
        assert!(!error.contains("private-folder"));
    }
    #[test]
    fn damaged_archive_and_unsafe_paths() {
        let t = Temp::new();
        let p = t.0.join("bad.zip");
        for name in ["../escape", "extra", "unexpected.sh"] {
            let mut out = collect(&t.0, crate::setup::fresh(), Some(&Planner::default())).unwrap();
            out.insert(name.into(), vec![1]);
            let mut z = ZipWriter::new(File::create(&p).unwrap());
            for (k, b) in out {
                z.start_file(k, SimpleFileOptions::default()).unwrap();
                z.write_all(&b).unwrap()
            }
            z.finish().unwrap();
            let error = prepare(&p, false).unwrap_err();
            assert!(!error.contains(name));
            assert!(error.contains(if name.starts_with("..") {
                "unsafe"
            } else {
                "Unexpected file"
            }));
        }
        assert!(!t.0.join("escape").exists());
    }
    #[test]
    fn missing_media_stops_export() {
        let t = Temp::new();
        let p = t.0.join("save.zip");
        let v = sample(&t.0);
        fs::remove_file(t.0.join("journal-v1/files/att_1.log")).unwrap();
        assert!(export(&t.0, &p, v, Some(&Planner::default())).is_err());
        assert!(!p.exists());
    }
    #[test]
    fn interrupted_transaction() {
        let t = Temp::new();
        let root = &t.0;
        let _ = start(root);
        let path = root.join(WORK);
        let b = fs::read(&path).unwrap();
        for digest in ["wrong".to_string(), hash(&b)] {
            atomic(&root.join(PENDING),&encode(&json!({"digest":digest,"before":{"workspace":crate::setup::fresh(),"planner":Planner::default()},"planner":Planner::default()})).unwrap()).unwrap();
            resume(&path).unwrap();
            assert!(!root.join(PENDING).exists());
            assert_eq!(root.join(UNDO).exists(), digest == hash(&b));
            assert_eq!(root.join(PLAN).exists(), digest == hash(&b));
        }
    }
    #[test]
    fn sparse_json_can_restore() {
        let t = Temp::new();
        let src = t.0.join("minimal.json");
        fs::write(&src, br#"{"schemaVersion":1,"items":[],"characters":[]}"#).unwrap();
        let prepared = prepare(&src, false).unwrap();
        let (store, r) = start(&t.0);
        install(&store, &r.data, &Planner::default(), &prepared).unwrap();
        let v = checked(&fs::read(&store.path).unwrap()).unwrap();
        assert!(v.get("playerTests").is_none());
    }
    #[test]
    fn reset_cancel_does_not_mutate() {
        let t = Temp::new();
        let (store, r) = start(&t.0);
        let mut app = App {
            page: 13,
            setup: None,
            store,
            reference: r,
            ..App::default()
        };
        let before = fs::read(&app.store.path).unwrap();
        let _ = app.update(Msg::Backup(Action::Reset));
        assert!(app.backups.pending.is_some());
        let _ = app.update(Msg::Backup(Action::Cancel));
        assert!(app.backups.pending.is_none());
        assert_eq!(fs::read(&app.store.path).unwrap(), before);
        assert!(!app.undo_path().exists());
    }
    #[test]
    fn stale_workspace_rejected() {
        let t = Temp::new();
        let (store, r) = start(&t.0);
        let import = prepare(&store.path, false).unwrap();
        let mut v = r.data.clone();
        v["other"] = json!("changed");
        atomic(&store.path, &encode(&v).unwrap()).unwrap();
        assert!(install(&store, &r.data, &Planner::default(), &import).is_err());
        assert!(!t.0.join(UNDO).exists());
    }

    #[test]
    fn linked_copy_preserves_records_and_copies_current_files() {
        let t = Temp::new();
        let (mut store, mut r) = start(&t.0);
        let mut data = sample(&t.0);
        for (key, _, _) in SOURCES {
            data[key][0]["attachments"][0]["nativeFile"] = json!(false);
        }
        store.commit(&mut r, data).unwrap();
        assert_eq!(linked_count(&r.data), 3);
        let calls = std::cell::Cell::new(0);
        assert!(copy_linked(&mut store, &mut r, |_| {
            calls.set(calls.get() + 1);
            if calls.get() == 1 {
                Ok(b"Test log".to_vec())
            } else {
                Err("Missing file".into())
            }
        })
        .is_err());
        let count = || fs::read_dir(t.0.join("notes-v1/files")).unwrap().count();
        let partial = count();
        assert_eq!(linked_count(&r.data), 3);
        assert_eq!(
            copy_linked(&mut store, &mut r, |_| Ok(b"Test log".to_vec())).unwrap(),
            3
        );
        assert_eq!(linked_count(&r.data), 0);
        assert_eq!(count(), partial);
        for (key, folder, _) in SOURCES {
            let a = &r.data[key][0]["attachments"][0];
            assert_eq!(a["caption"], "Keep");
            assert_eq!(
                fs::read(files::attachment_path(&t.0.join(folder), a, None, "").unwrap()).unwrap(),
                b"Test log"
            );
        }
    }
    #[test]
    fn portable_exports_exclude_history() {
        let t = Temp::new();
        let mut v = sample(&t.0);
        v["nativePreviousNotes"] = json!([{"title":"OLD-TITLE-ONLY"}]);
        v["notes"][0]["originalContent"] = json!("OLD-BODY-ONLY");
        for (name, planner) in [
            ("private.zip", Some(Planner::default())),
            ("current.json", None),
        ] {
            let dest = t.0.join(name);
            export(&t.0, &dest, v.clone(), planner.as_ref()).unwrap();
            let prepared = prepare(&dest, false).unwrap();
            assert!(prepared.data["nativePreviousNotes"].is_null());
            assert!(prepared.data["notes"][0]["originalContent"].is_null());
            assert_eq!(prepared.data["notes"][0]["title"], "Test");
            assert_eq!(v["nativePreviousNotes"][0]["title"], "OLD-TITLE-ONLY");
        }
    }
    #[test]
    fn stale_checklist_preserves_the_first_writer() {
        let t = Temp::new();
        let p = t.0.join(PLAN);
        let old = Planner::default();
        let mut first = old.clone();
        first.tasks.push(Entry {
            title: "First".into(),
            done: false,
        });
        first.save_checked(&p, &old).unwrap();
        assert!(old.save_checked(&p, &old).is_err());
        assert_eq!(Planner::load(&p).unwrap(), first);
        let (s, _) = start(&t.0);
        let _lock = s.lock().unwrap();
        assert!(old.save_checked(&p, &first).is_err());
    }
    #[test]
    fn cleanup_only_clears_known_recovery_data() {
        let t = Temp::new();
        let (mut s, mut r) = start(&t.0);
        let mut v = sample(&t.0);
        v["nativePreviousNotes"] = json!([{"title":"Private"}]);
        s.commit(&mut r, v).unwrap();
        assert!(s.backup().exists());
        let other = t.0.join("notes-v1/unsaved-1.json");
        fs::write(&other, b"keep").unwrap();
        clear_history(&s, &mut r).unwrap();
        assert!(r.data["nativePreviousNotes"].is_null());
        assert!(!s.backup().exists());
        assert!(other.exists());
        assert!(t.0.join("journal-v1/files/att_1.log").exists());
        assert_eq!(r.data, checked(&fs::read(s.path).unwrap()).unwrap());
    }
    #[test]
    fn save_and_backup_capacity_agree() {
        let t = Temp::new();
        let (mut s, mut r) = start(&t.0);
        let mut v = r.data.clone();
        v["items"] = Value::Array(
            (0..5001)
                .map(|i| json!({"id":i.to_string(),"type":"daily","title":"Test"}))
                .collect(),
        );
        assert!(s.commit(&mut r, v.clone()).is_err());
        assert!(validate(&v).is_err());
        assert!(capacity(&r.data, limit(WORK) + 1, None).is_err());
        v["items"].as_array_mut().unwrap().pop();
        s.commit(&mut r, v.clone()).unwrap();
        validate(&v).unwrap();
    }
    #[test]
    fn malformed_settings_and_duplicate_build_ids_are_rejected() {
        let mut v = crate::setup::fresh();
        v["settings"]["nativeTaskFilters"] = json!(false);
        assert!(validate(&v).is_err());
        v["settings"]["nativeTaskFilters"] = json!({});
        v["companions"][0]["builds"] = json!([{"id":"b"},{"id":"b"}]);
        assert!(validate(&v).is_err());
        let t = Temp::new();
        let p = t.0.join("test");
        fs::write(&p, b"hello").unwrap();
        assert!(crate::data::bounded(&p, 4).is_err());
        assert_eq!(crate::data::bounded(&p, 5).unwrap(), b"hello");
    }
    #[test]
    fn protected_round_trip_and_rejections() {
        let src = Temp::new();
        let dst = Temp::new();
        let path = dst.0.join("save.eccbackup");
        let phrase = "a very long passphrase ✨";
        let checklist = Planner {
            tasks: vec![Entry {
                title: "personal entry".into(),
                done: false,
            }],
        };
        export_full(
            &src.0,
            &path,
            sample(&src.0),
            Some(&checklist),
            Some(phrase),
        )
        .unwrap();
        let raw = fs::read(&path).unwrap();
        assert!(raw.starts_with(b"ECCBAK01"));
        assert!(prepare_inner(&path, false, Some("incorrect passphrase")).is_err());
        let mut damaged = raw.clone();
        damaged[40] ^= 1;
        assert!(protected::open(damaged, phrase).is_err());
        assert!(protected::open(raw[..35].to_vec(), phrase).is_err());
        let pending = prepare_inner(&path, false, Some(phrase)).unwrap();
        assert_eq!(pending.media.len(), 3);
        assert_eq!(pending.planner.as_ref(), Some(&checklist));
        assert_eq!(fs::read_dir(&dst.0).unwrap().count(), 1);
        let (store, r) = start(&dst.0);
        install(&store, &r.data, &Planner::default(), &pending).unwrap();
        assert_eq!(Planner::load(&dst.0.join(PLAN)).unwrap(), checklist);
    }
    #[test]
    fn password_prompt_cancel_and_mismatch() {
        let mut a = App::default();
        a.page = 13;
        a.setup = None;
        a.store.native = true;
        a.store.blocked = false;
        use Action::*;
        let secret = Secret("a very long passphrase".to_string().into());
        assert!(!format!("{secret:?}").contains("passphrase"));
        for m in [Protect, Enter(false, secret), Submit] {
            let _ = a.backup_update(m);
        }
        assert!(a.backups.status.contains("match"));
        assert!(!a.backups.busy);
        let _ = a.backup_update(Cancel);
        assert!(a.backups.prompt.is_none() && a.backups.password.0.is_empty());
    }
    #[test]
    fn rejected_imports_preserve_workspace_and_recovery() {
        let t = Temp::new();
        let root = &t.0;
        let _ = start(root);
        let original = collect(root, sample(root), Some(&Planner::default())).unwrap();
        let path = root.join("invalid.zip");
        let before = fs::read(root.join(WORK)).unwrap();
        fs::write(root.join(UNDO), b"prior recovery").unwrap();
        for (name, bytes) in [
            ("manifest.json", b"{".to_vec()),
            ("manifest.json", vec![0; limit("manifest.json") + 1]),
            (WORK, b"{}".to_vec()),
            ("Manifest.json", vec![]),
        ] {
            let mut files = original.clone();
            files.insert(name.into(), bytes);
            write_zip(File::create(&path).unwrap(), files).unwrap();
            assert!(!prepare(&path, false).unwrap_err().is_empty());
        }
        let mut z = ZipWriter::new(File::create(&path).unwrap());
        z.add_symlink(WORK, "manifest.json", SimpleFileOptions::default())
            .unwrap();
        drop(z.finish().unwrap());
        assert!(prepare(&path, false).is_err());
        assert_eq!(fs::read(root.join(WORK)).unwrap(), before);
        assert_eq!(fs::read(root.join(UNDO)).unwrap(), b"prior recovery");
        assert_eq!(
            fs::read(root.join("notes-v1/files/att_1.log")).unwrap(),
            b"guide"
        );
        assert!(!root.join(PENDING).exists());
    }

    fn shared_sample(root: &Path) -> Value {
        let mut data = sample(root);
        for (group, base, _) in SOURCES {
            let dir = root.join(base).join("files");
            fs::copy(dir.join("att_1.log"), dir.join("att_2.log")).unwrap();
            let list = data[group][0]["attachments"].as_array_mut().unwrap();
            let mut second = list[0].clone();
            second["id"] = json!("att_2");
            second["caption"] = json!("Separate caption");
            second["name"] = json!("second.log");
            list.push(second);
        }
        data
    }

    // Reproduce the Beta 9 transport metadata with valid manifest hashes.
    fn old_shared_archive(root: &Path, data: Value) -> Vec<u8> {
        let mut files = collect(root, data, Some(&Planner::default())).unwrap();
        let mut old = checked(&files.remove(WORK).unwrap()).unwrap();
        for (group, _, _) in SOURCES {
            let list = old[group][0]["attachments"].as_array_mut().unwrap();
            let old_id = list[0]["id"].clone();
            list[1].as_object_mut().unwrap().remove("nativeBlob");
            list[1]["id"] = old_id;
        }
        let bytes = encode(&old).unwrap();
        assert!(checked(&bytes).is_err());
        files.insert(WORK.into(), bytes);
        files.remove("manifest.json");
        let sums: BTreeMap<_, _> = files.iter().map(|(name, b)| (name, hash(b))).collect();
        files.insert(
            "manifest.json".into(),
            encode(&json!({"format":"eso-native-1","sha256":sums})).unwrap(),
        );
        let mut buf = std::io::Cursor::new(Vec::new());
        write_zip(&mut buf, files).unwrap();
        buf.into_inner()
    }

    fn check_shared_round_trip(password: Option<&str>) {
        let src = Temp::new();
        let dst = Temp::new();
        let data = shared_sample(&src.0);
        let old_zip = old_shared_archive(&src.0, data.clone());
        let old = dst.0.join(if password.is_some() {
            "received.bin"
        } else {
            "old.zip"
        });
        if let Some(pass) = password {
            protected::write(File::create(&old).unwrap(), pass, old_zip).unwrap();
        } else {
            fs::write(&old, old_zip).unwrap();
        }
        assert_eq!(needs_password(&old).unwrap(), password.is_some());
        let original = fs::read(&old).unwrap();
        let recovered = prepare_inner(&old, false, password).unwrap();
        assert_eq!(fs::read(&old).unwrap(), original);
        let new_file = dst.0.join("new.zip");
        export_full(&src.0, &new_file, data, Some(&Planner::default()), password).unwrap();
        drop(src);
        let fresh = prepare_inner(&new_file, false, password).unwrap();
        assert_eq!(fresh.media.len(), 3);
        assert_eq!(fresh.data, recovered.data);
        let (store, r) = start(&dst.0);
        install(&store, &r.data, &Planner::default(), &recovered).unwrap();
        let mut restored = checked(&fs::read(store.path).unwrap()).unwrap();
        for (group, base, _) in SOURCES {
            let list = restored[group][0]["attachments"].as_array_mut().unwrap();
            assert_eq!(list.len(), 2);
            assert_ne!(list[0]["id"], list[1]["id"]);
            assert_eq!(list[0]["name"], "Test.LOG");
            assert_eq!(list[0]["caption"], "Keep");
            assert_eq!(list[1]["name"], "second.log");
            assert_eq!(list[1]["caption"], "Separate caption");
            let path =
                |item: &Value| files::attachment_path(&dst.0.join(base), item, None, "").unwrap();
            assert_eq!(path(&list[0]), path(&list[1]));
            list.remove(0);
            assert!(path(&list[0]).is_file());
        }
        let again = dst.0.join("again.zip");
        export(&dst.0, &again, restored, Some(&Planner::default())).unwrap();
        let reopened = prepare(&again, false).unwrap();
        for (group, _, _) in SOURCES {
            let list = reopened.data[group][0]["attachments"].as_array().unwrap();
            assert_eq!(list.len(), 1);
            assert_eq!(list[0]["caption"], "Separate caption");
        }
    }

    #[test]
    fn duplicate_attachment_zip_round_trip() {
        check_shared_round_trip(None)
    }

    #[test]
    fn duplicate_attachment_protected_round_trip() {
        check_shared_round_trip(Some("local synthetic backup"))
    }

    fn years_of_use(days: i64, tasks: usize) {
        let src = Temp::new();
        let dst = Temp::new();
        let now = "2022-01-01T16:00:00Z".parse::<chrono::DateTime<chrono::Utc>>().unwrap();
        let mut v = shared_sample(&src.0);
        v["settings"] = json!({"timeZone":"America/New_York","autoReset":true,"nativeTaskCharacter":"hero"});
        v["characters"] = json!([{"id":"hero","name":"Fictional Hero","activeBuildId":"build"}]);
        v["playerBuilds"] = json!([{"id":"build","characterId":"hero","name":"Trial build"}]);
        v["playerTests"][0]["playerBuildId"] = json!("build");
        v["startingBalances"] = json!({"carried":100,"bank":250});
        v["items"] = json!([{"type":"daily","id":"daily","completed":true},{"type":"weekly","id":"weekly","completed":true}]);
        v = crate::cycles::advance(&v, now, true).unwrap().unwrap().0;
        let mut weeks = 0;
        for day in 1..=days {
            v["items"][0]["completed"] = json!(true);
            let (next, reset) = crate::cycles::advance(&v, now + chrono::Duration::days(day), false)
                .unwrap().unwrap();
            assert!(reset[0] && next["items"][0]["completed"] == false);
            weeks += i64::from(reset[1]);
            v = next;
        }
        assert!((weeks - days / 7).abs() <= 1);
        for i in 2..tasks {
            v["items"].as_array_mut().unwrap().push(json!({"id":format!("goal_{i}"),"type":"goal","title":"Synthetic goal","characterId":"hero"}));
        }
        v["transactions"] = Value::Array((0..days).map(|i|json!({"id":format!("t{i}"),"kind":"income","account":"carried","amount":10,"date":(now+chrono::Duration::days(i)).to_rfc3339()})).collect());
        let (mut src_store, mut saved) = start(&src.0);
        src_store.commit(&mut saved, v.clone()).unwrap();
        let reopened = checked(&fs::read(src_store.path).unwrap()).unwrap();
        assert_eq!(v, reopened);
        let zip = dst.0.join("original.zip");
        fs::write(&zip, old_shared_archive(&src.0, reopened.clone())).unwrap();
        let legacy = prepare(&zip, false).unwrap();
        let path = dst.0.join("years.eccbackup");
        let pass = Some("synthetic profile only");
        export_full(&src.0, &path, reopened, Some(&Planner::default()), pass).unwrap();
        let (store, old) = start(&dst.0);
        let before = fs::read(&store.path).unwrap();
        assert!(prepare_inner(&path, false, Some("wrong")).is_err());
        assert_eq!(fs::read(&store.path).unwrap(), before);
        let prepared = prepare_inner(&path, false, pass).unwrap();
        assert_eq!(prepared.data, legacy.data);
        install(&store, &old.data, &Planner::default(), &prepared).unwrap();
        let restored = checked(&fs::read(&store.path).unwrap()).unwrap();
        for field in ["characters", "playerBuilds", "transactions", "items"] {
            assert_eq!(restored[field], v[field])
        }
        assert_eq!(restored["settings"]["nativeTaskCharacter"], "hero");
        assert_eq!(restored["playerTests"][0]["playerBuildId"], "build");
        assert_eq!(crate::economy::balances(&restored).total(), Some(350 + 10 * i128::from(days)));
        for (group, base, _) in SOURCES {
            for item in restored[group][0]["attachments"].as_array().unwrap() {
                let p = files::attachment_path(&dst.0.join(base), item, None, "").unwrap();
                assert_eq!(fs::read(p).unwrap(), if group == "notes" { &b"guide"[..] } else { &b"damage"[..] });
            }
        }
    }
    #[test]
    fn multi_year_recovery() {
        years_of_use(3 * 365, 120)
    }
    #[test]
    #[ignore = "larger pre-release fixture"]
    fn decade_at_task_limit() {
        years_of_use(3653, 5000)
    }
}
