use super::*;
use iced::widget::column;
use serde_json::json;
use std::path::Path as FilePath;
pub(crate) const EXT: &[&str] = &["txt", "csv", "log", "png", "jpg", "jpeg", "webp"];
pub(crate) enum Preview {
    Text(String),
    Image(iced::widget::image::Handle),
}
pub(crate) fn extension(p: &FilePath) -> Result<String, String> {
    let e = p
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    if !EXT.contains(&e.as_str()) {
        return Err("Choose a PNG, JPEG, WebP, TXT, CSV or LOG file.".into());
    }
    Ok(e)
}
fn read(p: &FilePath) -> Result<Vec<u8>, String> {
    crate::data::bounded(p, 25 << 20).map_err(|e| format!("File unavailable. {e}"))
}
pub(crate) fn id(x: &str) -> Result<&str, String> {
    if x.is_empty()
        || x.len() > 100
        || !x
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("Invalid file identifier".into());
    }
    Ok(x)
}
impl Editor {
    pub(super) fn attach(&mut self, p: &FilePath) -> Result<(), String> {
        let a = copy_file(&self.dir, p)?;
        self.note_mut().attachments.push(a);
        self.change();
        self.tool = 4;
        self.inspection = None;
        Ok(())
    }
    pub(super) fn inspect(&self, i: usize) -> Result<Preview, String> {
        let a = self.note().attachments.get(i).ok_or("No attachment")?;
        preview(&self.dir, a, self.note().original["id"].as_str(), "notes")
    }
    pub(super) fn files_view(&self) -> Element<'_, Msg> {
        let mut list = column![
            row![
                crate::keys::button(crate::typography::button_text("Back to editor")).on_press(Tools(4)),
                crate::keys::button(crate::typography::button_text("Add file")).on_press(Dialog(5))
            ]
            .spacing(10),
            text(format!(
                "{} · {} attachments",
                self.note().title,
                self.note().attachments.len()
            ))
            .size(23),
            text("PNG, JPEG, WebP, TXT, CSV or LOG · up to 25 MiB each")
                .style(crate::appearance::paint(MUTED)),
            text(&self.status).style(crate::appearance::paint(GOLD))
        ]
        .spacing(14);
        for (i, a) in self.note().attachments.iter().enumerate() {
            let mut card = column![
                text(a["name"].as_str().unwrap_or("Attachment")).size(18),
                text_input("Optional caption", a["caption"].as_str().unwrap_or(""))
                    .on_input(move |x| Caption(i, x)),
                row![
                    crate::keys::button(crate::typography::button_text("Preview")).on_press(Inspect(i)),
                    crate::keys::button(crate::typography::button_text("Remove"))
                        .style(button::danger)
                        .on_press(Detach(i))
                ]
                .spacing(10)
            ]
            .spacing(10);
            if let Some((_, v)) = self.inspection.as_ref().filter(|(k, _)| *k == i) {
                match v {
                    Preview::Text(t) => card = card.push(scrollable(text(t)).height(250)),
                    Preview::Image(h) => {
                        card = card.push(iced::widget::image(h.clone()).width(Fill).height(360))
                    }
                }
            }
            list = list.push(container(card).padding(16).style(container::rounded_box))
        }
        scrollable(list.padding(12)).height(Fill).into()
    }
}

pub(crate) fn copy_file(dir: &FilePath, p: &FilePath) -> Result<serde_json::Value, String> {
    let ext = extension(p)?;
    let data = read(p)?;
    let key = format!("att_{}", store::id());
    let folder = dir.join("files");
    if crate::platform::is_link(&folder) || crate::platform::is_link(dir) {
        return Err("Unexpected file directory".into());
    }
    store::atomic(&folder.join(format!("{key}.{ext}")), &data)?;
    Ok(
        json!({"id":key,"name":p.file_name().unwrap_or_default().to_string_lossy(),"nativeFile":true,"size":data.len(),"createdAt":chrono::Utc::now().to_rfc3339(),"caption":""}),
    )
}
// Shared backup files are always addressed by their verified content digest.
pub(crate) fn blob_id(key: &str) -> Result<&str, String> {
    if key.len() == 65
        && key.starts_with('b')
        && key
            .bytes()
            .skip(1)
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
    {
        Ok(key)
    } else {
        Err("Invalid attachment storage identifier".into())
    }
}
pub(crate) fn attachment_path(
    dir_base: &FilePath,
    a: &serde_json::Value,
    record_id: Option<&str>,
    section: &str,
) -> Result<PathBuf, String> {
    let key = id(a["id"].as_str().unwrap_or(""))?;
    let key = if a["nativeFile"] == true && a.get("nativeBlob").is_some() {
        blob_id(a["nativeBlob"].as_str().unwrap_or(""))?
    } else {
        key
    };
    let ext = extension(FilePath::new(a["name"].as_str().unwrap_or("")))?;
    let mut dir;
    let parts;
    if a["nativeFile"] == true {
        dir = dir_base.to_owned();
        parts = vec!["files"]
    } else {
        let owner = id(a["owner"].as_str().or(record_id).unwrap_or(""))?;
        dir = std::env::var_os("ESO_REFERENCE")
            .map(PathBuf::from)
            .and_then(|p| p.parent().map(FilePath::to_owned))
            .or_else(|| {
                dirs::document_dir()
                    .or_else(|| dirs::home_dir().map(|p| p.join("Documents")))
                    .map(|p| p.join("ESO Command Center"))
            })
            .ok_or("No original folder")?;
        parts = vec!["attachments", section, owner]
    }
    if crate::platform::is_link(&dir) {
        return Err("Unexpected folder link".into());
    }
    for part in parts.into_iter().chain([format!("{key}.{ext}").as_str()]) {
        dir.push(part);
        if crate::platform::is_link(&dir) {
            return Err("Symbolic links are unsupported".into());
        }
    }
    Ok(dir)
}
pub(crate) fn preview(
    dir_base: &FilePath,
    a: &serde_json::Value,
    record_id: Option<&str>,
    section: &str,
) -> Result<Preview, String> {
    let dir = attachment_path(dir_base, a, record_id, section)?;
    let ext = extension(&dir)?;
    let bytes = read(&dir)?;
    if EXT[..3].contains(&ext.as_str()) {
        let n = bytes.len().min(65536);
        return Ok(Preview::Text(format!(
            "{}{}",
            String::from_utf8_lossy(&bytes[..n]),
            if n < bytes.len() {
                "\n… Preview limited to 64 KiB"
            } else {
                ""
            }
        )));
    }
    let img = store::decode_image(&bytes)?
        .thumbnail(1800, 1200)
        .to_rgba8();
    Ok(Preview::Image(iced::widget::image::Handle::from_rgba(
        img.width(),
        img.height(),
        img.into_raw(),
    )))
}
