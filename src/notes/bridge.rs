// The parent owns workspace writes. Never save a stale clone of the other sections.
use super::*;
use serde_json::{json, Value};
use std::path::Path;

fn field<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}
pub(super) fn parse_doc(v: &Value) -> Result<Doc, String> {
    if !v["nativeDoc"].is_null() {
        return serde_json::from_value(v["nativeDoc"].clone())
            .map_err(|e| format!("Invalid saved document. {e}"));
    }
    let text = field(v, "content");
    // Original Tauri notes are Markdown. Preserve ordinary single line breaks.
    Ok(formats::markdown(text))
}
fn tags(v: &Value) -> String {
    v["tags"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_else(|| field(v, "tags").into())
}
fn note(v: &Value) -> Result<Note, String> {
    if !v.is_object() {
        return Err("Invalid note record".into());
    }
    Ok(Note {
        folder: field(v, "folder").into(),
        attachments: v["attachments"].as_array().cloned().unwrap_or_default(),
        original: v.clone(),
        title: field(v, "title").into(),
        category: field(v, "category").into(),
        tags: tags(v),
        archived: v["archived"] == true,
        pinned: v["pinned"] == true,
        source: v["nativeDraft"].as_str().map(String::from),
        doc: parse_doc(v)?,
    })
}
pub(super) fn book(value: &Value, active: &str) -> Result<Book, String> {
    let mut notes = Vec::new();
    if !value.is_null() {
        let mut remaining = 1_000_000usize;
        for record in value.as_array().ok_or("Expected notes array")? {
            if record["nativeDoc"].is_null() && field(record, "content").len() > 4 << 20 {
                return Err("Plain note exceeds 4 MiB".into());
            }
            let item = note(record)?;
            remaining = remaining
                .checked_sub(item.doc.0.len())
                .ok_or("Notebook exceeds one million characters")?;
            notes.push(item)
        }
    }
    if notes.is_empty() {
        notes.push(Note::blank())
    }
    let index = notes
        .iter()
        .position(|n| !active.is_empty() && n.original["id"] == active)
        .or_else(|| notes.iter().position(|n| !n.archived))
        .unwrap_or(0);
    Ok(Book {
        notes,
        active: index,
    })
}
fn encode(n: &Note) -> Result<Value, String> {
    let mut v = n.original.clone();
    let new = v.is_null();
    if new {
        v = json!({"type":"General Note","createdAt":chrono::Utc::now().to_rfc3339(),"attachments":[]})
    }
    if field(&v, "folder") != n.folder {
        v["folder"] = json!(n.folder);
    }
    if !n.attachments.is_empty() || v["attachments"].is_array() {
        v["attachments"] = json!(n.attachments)
    }
    if field(&v, "id").is_empty() {
        v["id"] = json!(format!("note_{}", store::id()))
    }
    for (key, x) in [("title", &n.title), ("category", &n.category)] {
        if new || field(&v, key) != x {
            v[key] = json!(x)
        }
    }
    if new || tags(&v) != n.tags {
        v["tags"] = json!(n
            .tags
            .split(',')
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>())
    }
    for (key, x) in [("pinned", n.pinned), ("archived", n.archived)] {
        if new || (v[key] == true) != x {
            v[key] = json!(x)
        }
    }
    if n.source.as_deref() != v["nativeDraft"].as_str() {
        v["nativeDraft"] = json!(n.source)
    }
    if new || parse_doc(&v)? != n.doc {
        if !new && v["nativeDoc"].is_null() {
            v["originalContent"] = v["content"].clone()
        }
        v["nativeDoc"] = serde_json::to_value(&n.doc).map_err(|e| e.to_string())?;
        v["content"] = json!(formats::export(&n.doc, "md"));
    }
    if v != n.original {
        v["updatedAt"] = json!(chrono::Utc::now().to_rfc3339())
    }
    Ok(v)
}
impl Editor {
    fn empty_page(&self) -> bool {
        self.native
            && self.note().folder.is_empty()
            && self.note().attachments.is_empty()
            && self.book.notes.len() == 1
            && self.note().original.is_null()
            && self.note().title == "Untitled"
            && self.note().category == "General"
            && self.note().tags.is_empty()
            && !self.note().archived
            && !self.note().pinned
            && self.note().source.is_none()
            && self.note().doc == Doc::plain("")
    }
    pub(super) fn drop_placeholder(&mut self) {
        if self.empty_page() {
            self.book.notes.clear()
        }
    }
    pub(crate) fn workspace(v: &Value, dir: PathBuf) -> Result<Self, String> {
        let b = book(&v["notes"], field(v, "nativeActiveNote"))?;
        let mut ed = Self::build(dir, b, "Notes  ·  Autosave on".into(), false, None, true);
        ed.load_extras(v)?;
        if ed.note().archived {
            ed.filter = "Archived".into()
        }
        Ok(ed)
    }
    fn persist(
        &mut self,
        storage: &mut crate::store::Store,
        r: &mut crate::data::Reference,
    ) -> Result<(), String> {
        self.requested = false;
        if !self.dirty {
            self.status = "Saved".into();
            return Ok(());
        }
        self.sync();
        let empty = self.empty_page();
        let list = if empty {
            vec![]
        } else {
            self.book
                .notes
                .iter()
                .map(encode)
                .collect::<Result<Vec<_>, _>>()?
        };
        let mut next = r.data.clone();
        self.write_extras(&mut next, &list)?;
        for (i,old) in crate::companions::rows(&r.data,"notes").iter().enumerate(){
            if field(old,"id").is_empty(){continue}
            if let Some(note)=list.iter().find(|n|n["id"]==old["id"]){
                crate::recovery::detached(&mut next,"notes",old,note)?;
            }else{
                crate::recovery::keep(&mut next,"notes",i,old.clone())?;
            }
        }
        if next["notes"].as_array() != Some(&list) {
            next["nativePreviousNotes"] = next["notes"]
                .as_array()
                .map(|a| Value::Array(a.clone()))
                .unwrap_or(json!([]));
            next["notes"] = Value::Array(list.clone());
        }
        next["nativeActiveNote"] = list
            .get(self.book.active)
            .map(|x| x["id"].clone())
            .unwrap_or(Value::Null);
        if next != r.data {
            let backup = self.dir.join("before-phase8c.json");
            if !backup.try_exists().map_err(|e| e.to_string())? {
                store::atomic(
                    &backup,
                    &serde_json::to_vec(&r.data).map_err(|e| e.to_string())?,
                )?
            }
            storage.commit(r, next)?;
        }
        for (n, raw) in self.book.notes.iter_mut().zip(list) {
            n.original = raw
        }
        self.extra.versions = next_versions(&r.data);
        self.dirty = false;
        self.status = "Saved in Command Center".into();
        Ok(())
    }
    fn restore_notes(&mut self, v: &Value) -> Result<(), String> {
        self.ask = 0;
        if !v["nativePreviousNotes"].is_array() {
            return Err("No previous notes save yet.".into());
        }
        if self.dirty {
            self.sync();
            store::atomic(
                &self.dir.join(format!("unsaved-{}.json", store::id())),
                &serde_json::to_vec(&self.book).map_err(|e| e.to_string())?,
            )?
        }
        self.book = book(&v["nativePreviousNotes"], "")?;
        self.extra.tabs.clear();
        self.activate();
        self.query.clear();
        self.filter = "All notes".into();
        self.change();
        self.requested = true;
        Ok(())
    }
    pub(super) fn import_book(&mut self, path: &Path) -> Result<(), String> {
        let mut b = store::load(path)?;
        if b.notes
            .iter()
            .chain(&self.book.notes)
            .map(|n| n.doc.0.len())
            .sum::<usize>()
            > 1_000_000
        {
            return Err("Import would exceed the notebook limit".into());
        }
        let dir = path.parent().ok_or("No image directory")?;
        let mut ids = std::collections::HashMap::<String, String>::new();
        for n in &mut b.notes {
            n.original = Value::Null;
            for a in &mut n.doc.0 {
                let Some(block) = a.end.as_mut() else {
                    continue;
                };
                if block.image.is_empty() {
                    continue;
                }
                let old = block.image.clone();
                if !ids.contains_key(&old) {
                    let source = store::imgpath(dir, &old);
                    if crate::platform::is_link(&source)
                        || crate::platform::is_link(&dir.join("images"))
                    {
                        return Err("Expected a local notebook image".into());
                    }
                    ids.insert(old.clone(), store::add_image(&self.dir, &source)?);
                }
                block.image = ids[&old].clone();
                if let Some(s) = &mut n.source {
                    *s = s.replace(
                        &format!("images/{old}.png"),
                        &format!("images/{}.png", block.image),
                    )
                }
            }
        }
        self.sync();
        self.drop_placeholder();
        let count = b.notes.len();
        let start = self.book.notes.len();
        self.book.notes.append(&mut b.notes);
        self.book.active = start + b.active;
        self.activate();
        self.filter = "All notes".into();
        self.query.clear();
        self.change();
        self.status = format!("Imported {count} copies. Original notebook unchanged.");
        Ok(())
    }
}
impl crate::App {
    pub(crate) fn save_notes(&mut self) -> bool {
        if let Some(e) = &mut self.editor {
            if let Err(reason) = e.persist(&mut self.store, &mut self.reference) {
                e.ask = 0;
                e.status = format!("Could not save. {reason} Export your edits before leaving.");
                return false;
            }
        }
        true
    }
    pub(crate) fn note_action(&mut self, m: Msg) -> Task<crate::Msg> {
        if let Msg::Extra(extra::Action::Follow(ref key)) = m {
            if !key.starts_with("note/") {
                return self.follow_record(key);
            }
        }
        // Flush pending text and attachments before capturing the deletion.
        if matches!(m,Msg::Confirm) && self.editor.as_ref().is_some_and(|e|matches!(e.ask,1|6))
            && !self.save_notes(){return Task::none()}
        let Some(e) = &mut self.editor else {
            return Task::none();
        };
        let task = if matches!(m, Msg::Confirm) && e.ask == 2 {
            if let Err(x) = e.restore_notes(&self.reference.data) {
                e.status = x
            }
            Task::none()
        } else {
            let unchecked = match &m {
                Msg::Check(i)
                    if !e.source && *i <= e.f.doc.len() && e.f.doc.block(*i).kind == 7 =>
                {
                    Some(*i)
                }
                _ => None,
            };
            let result = e.update(m).map(crate::Msg::Notes);
            if unchecked.is_some_and(|i| e.f.doc.block(i).kind == 6) {
                crate::sounds::notify(&self.reference.data, crate::sounds::Cue::Undo)
            }
            result
        };
        if e.requested {
            self.save_notes();
        }
        task
    }
}
