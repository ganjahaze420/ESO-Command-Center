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
mod validation;
pub(crate) use validation::{capacity, validate};

// Share path validation, deduplication and portable IDs between active rows
// and retained media. The group metadata never supplies a filesystem path.
fn media_rows<'a>(d:&'a mut Value,key:&str)->Vec<&'a mut Value>{
    let mut out=Vec::new();
    let Some(map)=d.as_object_mut() else{return out};
    for (group,list) in map{
        let Some(records)=list.as_array_mut() else{continue};
        if group==key{out.extend(records.iter_mut())}
        else if group==crate::recovery::BIN{
            for item in records{
                let Some(fields)=item.as_object_mut() else{continue};
                let selected=fields.get("kind").is_some_and(|v|v==key) ||
                    (fields.get("kind").is_some_and(|v|v=="attachment") && fields.get("source").is_some_and(|v|v==key));
                for (field,v) in fields{
                    if field=="row" && selected{out.push(v)}
                    else if field=="related"{
                        for part in v.as_array_mut().into_iter().flatten(){
                            if part["kind"]==key{
                                if let Some(row)=part.get_mut("row"){out.push(row)}
                            }
                        }
                    }
                }
            }
        }
    }
    out
}
pub(crate) fn verify_retained(root:&Path,item:&Value)->Result<()>{
    let mut probe=json!({});
    probe[crate::recovery::BIN]=json!([item]);
    links(&mut probe,root,|dir,id,_,path|{
        if crate::platform::is_link(&root.join(dir)) || crate::platform::is_link(root.join(dir).parent().unwrap()){
            return Err("Unsupported linked media folder.".into())
        }
        load(&path,25*MB)?;
        Ok(id.to_owned())
    },MediaMode::Restore).map_err(|e|format!("Could not restore all files. The record is still in Recently Deleted. {e}"))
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
        for row in media_rows(v,key) {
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
        for row in media_rows(data,key) {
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
    // Legacy workspaces may omit notes. Mutable indexing would insert
    // a null value that fails list validation on export.
    if let Some(notes) = v.get_mut("notes").and_then(Value::as_array_mut) {
        for note in notes {
            if let Some(map) = note.as_object_mut() {
                map.remove("originalContent");
            }
        }
    }
    crate::recovery::prune(&mut v);
    if planner.is_none(){
        if let Some(bin)=v.get_mut(crate::recovery::BIN).and_then(Value::as_array_mut){
            bin.retain(|e|e["kind"]!="attachment");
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
mod archive_reader;
use archive_reader::{archive, parse_archive};
#[cfg(test)]
use archive_reader::allowed_entry;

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

mod recovery;
pub use recovery::{install, resume};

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
    if let Some(notes) = next.get_mut("notes").and_then(Value::as_array_mut) {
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

mod controller;
pub use controller::{Action, Prompt, Secret, State};

#[cfg(test)]
mod tests;
