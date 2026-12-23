use super::model::*;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub type Res<T> = Result<T, String>;
pub fn dir() -> PathBuf {
    std::env::var_os("ESO_NOTES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::data_local_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("eso-notes-lab-8b")
        })
}
pub fn atomic(p: &Path, b: &[u8]) -> Res<()> {
    let dir = p.parent().ok_or("Missing directory")?;
    if crate::platform::is_link(dir) {
        return Err("Unexpected note directory".into());
    }
    crate::data::private_dir(dir).map_err(err)?;
    let (tmp, mut f) = crate::data::temporary(p).map_err(err)?;
    let res = f
        .write_all(b)
        .and_then(|_| f.sync_all())
        .and_then(|_| crate::platform::publish(&tmp, p, true));
    if res.is_err() {
        let _ = fs::remove_file(tmp);
    }
    res.map_err(err)
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub fn load(path: &Path) -> Res<Book> {
    let book: Book =
        serde_json::from_slice(&crate::data::bounded(path, 25 << 20).map_err(err)?).map_err(err)?;
    if book.active >= book.notes.len() {
        return Err("No active note".into());
    }
    Ok(book)
}
#[cfg(test)]
pub fn save(dir: &Path, book: &Book) -> Res<()> {
    let p = dir.join("notes.json");
    if p.exists() {
        load(&p)?;
        atomic(
            &dir.join("previous.json"),
            &crate::data::bounded(&p, 25 << 20).map_err(err)?,
        )?
    }
    atomic(&p, &serde_json::to_vec(book).map_err(err)?)
}
#[cfg(test)]
pub fn recover(dir: &Path) -> Res<Book> {
    let b = load(&dir.join("previous.json"))?;
    let p = dir.join("notes.json");
    if p.exists() {
        atomic(
            &dir.join(format!("before-restore-{}.json", id())),
            &crate::data::bounded(&p, 25 << 20).map_err(err)?,
        )?
    }
    atomic(&p, &serde_json::to_vec(&b).map_err(err)?)?;
    Ok(b)
}
pub fn id() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
pub fn imgpath(dir: &Path, key: &str) -> PathBuf {
    dir.join("images").join(format!("{key}.png"))
}
pub fn add_image(dir: &Path, path: &Path) -> Res<String> {
    if fs::metadata(path).map_err(err)?.len() > 25 * 1024 * 1024 {
        return Err("Image exceeds 25 MiB".into());
    }
    save_image(dir, &crate::data::bounded(path, 25 << 20).map_err(err)?)
}
fn save_image(dir: &Path, data: &[u8]) -> Res<String> {
    if data.len() > 25 * 1024 * 1024 {
        return Err("Image exceeds 25 MiB".into());
    }
    let img = decode_image(data)?;

    let mut bytes = std::io::Cursor::new(Vec::new());
    img.write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(err)?;
    if bytes.get_ref().len() > 25 << 20 {
        return Err("Converted image exceeds the 25 MiB backup limit".into());
    }
    let key = format!("i{}", id());
    atomic(&imgpath(dir, &key), bytes.get_ref())?;
    Ok(key)
}

pub fn decode_image(data: &[u8]) -> Res<image::DynamicImage> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(data))
        .with_guessed_format()
        .map_err(err)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 << 20);
    r.limits(limits);
    r.decode().map_err(err)
}
// Only read local PNG companions produced by this editor. Never resolve arbitrary URLs.
pub fn import_images(
    dir: &Path,
    path: &Path,
    input: &str,
    doc: &mut Doc,
    markdown: bool,
) -> Res<()> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::collections::HashMap;
    let mut ids = HashMap::<String, String>::new();
    if !markdown && input.contains("data-id=") {
        let parsed = scraper::Html::parse_fragment(input);
        for elem in parsed.select(&scraper::Selector::parse("img[data-id]").unwrap()) {
            if let (Some(id), Some(data)) = (
                elem.attr("data-id"),
                elem.attr("src")
                    .and_then(|s| s.strip_prefix("data:image/png;base64,")),
            ) {
                let bytes = STANDARD.decode(data).map_err(err)?;
                ids.insert(id.into(), save_image(dir, &bytes)?);
            }
        }
    }
    for a in &mut doc.0 {
        let Some(block) = &mut a.end else { continue };
        let key = block.image.clone();
        if key.is_empty() {
            continue;
        }
        if markdown
            && !ids.contains_key(&key)
            && key
                .strip_prefix('i')
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|n| n.is_ascii_digit()))
        {
            let file = imgpath(path.parent().ok_or("Missing folder")?, &key);
            if file.is_file()
                && !crate::platform::is_link(&file)
                && !crate::platform::is_link(file.parent().unwrap())
            {
                ids.insert(key.clone(), add_image(dir, &file)?);
            }
        }
        block.image = ids.get(&key).cloned().unwrap_or_default()
    }
    Ok(())
}
