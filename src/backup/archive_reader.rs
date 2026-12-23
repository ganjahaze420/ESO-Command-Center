use super::*;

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
pub(super) fn allowed_entry(name: &str) -> bool {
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

pub(super) fn archive(p: &Path) -> Result<Files> {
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
pub(super) fn parse_archive(f: impl Read + std::io::Seek) -> Result<Files> {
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
