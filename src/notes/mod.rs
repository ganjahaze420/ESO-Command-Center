mod organize;
use organize::{Browse, Choice};
mod bridge;
pub(crate) mod extra;
mod print;
use extra::next_versions;
pub(crate) mod files;
mod formats;
mod model;
mod paper;
pub(crate) mod store;
use iced::{
    widget::{
        button, column, container, horizontal_space, row, scrollable, text, text_input,
    },
    Alignment, Color, Element, Fill, Task,
};
#[cfg(test)]
use iced::{Size, Theme};
use model::*;
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};
const GOLD: Color = iced::color!(0xe0b56b);
const SAGE: Color = iced::color!(0xa7c481);
const INK: Color = iced::color!(0xebe4d1);
const MUTED: Color = iced::color!(0xb0ad9b);
#[cfg(test)]
fn theme() -> Theme {
    Theme::custom(
        "Tamriel".into(),
        iced::theme::Palette {
            background: iced::color!(0x121510),
            text: INK,
            primary: SAGE,
            success: SAGE,
            danger: iced::color!(0xce7864),
        },
    )
}
#[derive(Debug, Clone)]
pub(crate) enum Msg {
    Extra(extra::Action),
    Picked(u128, u8, Option<PathBuf>),
    Caption(usize, String),
    Inspect(usize),
    Detach(usize),
    Home,
    WorkspaceSearch,
    Archive,
    Filter(String),
    Sort(String),
    Previous,
    Grid(model::Grid),
    Insert(String),
    Erase(bool),
    DeleteWord(bool),
    Span(usize, usize),
    ClearStyle,
    Paste(String),
    Go(usize, bool),
    All,
    Fmt(Format),
    Check(usize),
    Undo,
    Redo,
    Tools(u8),
    Menu(u8),
    Context(usize),
    CopySelection(bool),
    Zoom(i8),
    Field(u8, String),
    Select(usize),
    New,
    Duplicate,
    Pin,
    Ask(u8),
    Confirm,
    Save,
    Tick,

    Find,
    Replace(bool),
    Dialog(u8),
    Path(u8, Option<PathBuf>),
    Source,
    Preview,
    Apply,
    CancelSource,
    Table,
    ImageClear,
    Link,
    Visit,
    ToggleSide,
}
use Msg::*;
pub(crate) struct Editor {
    extra: extra::State,
    session: u128,
    picking: bool,
    inspection: Option<(usize, files::Preview)>,
    detach: usize,
    native: bool,
    requested: bool,
    filter: String,
    sort: String,
    book: Book,
    f: Frame,
    typing: Option<(u8, usize, Instant)>,
    undo: Vec<Frame>,
    redo: Vec<Frame>,
    dir: PathBuf,
    dirty: bool,
    when: Instant,
    rev: u64,
    refocus: u64,
    status: String,
    tool: u8,
    menu: u8,
    ask: u8,
    pending_html: Option<(PathBuf, String, usize)>,
    query: String,
    find: String,
    replace: String,
    url: String,
    zoom: i16,
    source: bool,
    preview: Option<Frame>,
    locked: bool,
    pub(crate) side: bool,
    _lock: Option<fs::File>,
}
impl Editor {
    #[cfg(test)]
    fn open(dir: PathBuf) -> Self {
        let guard = fs::create_dir_all(&dir)
            .and_then(|_| {
                fs::File::options()
                    .create(true)
                    .truncate(false)
                    .read(true)
                    .write(true)
                    .open(dir.join("session.lock"))
            })
            .ok()
            .filter(|f| f.try_lock().is_ok());
        let p = dir.join("notes.json");
        let mut locked = false;
        let (book, status) = if guard.is_none() {
            locked = true;
            (
                Book::default(),
                "Cannot lock the notes folder. Close other instances and restart.".into(),
            )
        } else if p.exists() {
            match store::load(&p) {
                Ok(b) => (b, "Loaded from disk".into()),
                Err(e) => {
                    locked = true;
                    (
                        Book::default(),
                        format!("Save unreadable. Use Recovery. {e}"),
                    )
                }
            }
        } else if dir.join("previous.json").exists() {
            locked = true;
            (Book::default(), "Save missing. Use Recovery.".into())
        } else {
            (Book::default(), "New notebook  ·  Autosave on".into())
        };
        Self::build(dir, book, status, locked, guard, false)
    }
    fn build(
        dir: PathBuf,
        book: Book,
        status: String,
        locked: bool,
        guard: Option<fs::File>,
        native: bool,
    ) -> Self {
        let mut app = Self {
            extra: Default::default(),
            session: 0,
            picking: false,
            inspection: None,
            detach: 0,
            native,
            requested: false,
            sort: "Manual".into(),
            filter: "Active".into(),
            book,
            f: Frame::new(Doc::plain("")),
            typing: None,
            undo: vec![],
            redo: vec![],
            dir,
            dirty: false,
            when: Instant::now(),
            rev: 0,
            refocus: 0,
            status,
            tool: 0,
            menu: 0,
            ask: 0,
            pending_html: None,
            query: String::new(),
            find: String::new(),
            replace: String::new(),
            url: String::new(),
            zoom: 100,
            source: false,
            preview: None,
            locked,
            side: true,
            _lock: guard,
        };
        app.activate();
        app
    }
    pub(crate) fn find_note(&self,id:&str)->Option<usize>{
        self.book.notes.iter().position(|n|n.original["id"]==id)
    }
    pub(crate) fn search_ready(&self)->bool {self.ask==0 && !self.locked}
    fn note(&self) -> &Note {
        &self.book.notes[self.book.active]
    }
    fn note_mut(&mut self) -> &mut Note {
        &mut self.book.notes[self.book.active]
    }
    fn activate(&mut self) {
        self.session = store::id();
        self.pending_html = None;
        self.picking = false;
        self.open_tab();
        self.extra.folds.clear();
        self.inspection = None;
        self.find.clear();
        self.source = self.note().source.is_some();
        self.f = Frame::new(
            self.note()
                .source
                .as_ref()
                .map_or_else(|| self.note().doc.clone(), |x| Doc::plain(x)),
        );
        self.typing = None;
        self.undo.clear();
        self.redo.clear();
        self.preview = None;
        self.ask = 0;
        self.tool = 0;
        self.rev += 1;
    }
    fn sync(&mut self) {
        if self.source {
            self.note_mut().source = Some(self.f.doc.text())
        } else {
            self.note_mut().doc = self.f.doc.clone()
        }
    }
    fn save(&mut self) -> bool {
        if self.locked {
            return false;
        }
        self.sync();
        if self.native {
            self.requested = true;
            return true;
        }
        #[cfg(not(test))]
        {
            self.status = "No active workspace".into();
            false
        }
        #[cfg(test)]
        {
            if !self.dirty && self.dir.join("notes.json").exists() {
                self.status = "Already saved".into();
                return true;
            }
            match store::save(&self.dir, &self.book) {
                Ok(()) => {
                    self.status = "Saved locally".into();
                    self.dirty = false;
                    true
                }
                Err(e) => {
                    self.status = format!("Save failed · {e}");
                    false
                }
            }
        }
    }
    fn change(&mut self) {
        self.dirty = true;
        self.when = Instant::now();
        self.rev += 1;
        self.extra.folds.clear();
        self.status = "Unsaved changes".into()
    }
    fn group(&mut self, kind: u8) {
        if self.typing.is_some_and(|(last, pos, at)| {
            last == kind && pos == self.f.cursor && at.elapsed() < Duration::from_millis(850)
        }) && self.f.range().is_empty()
        {
            self.change()
        } else {
            self.remember()
        }
    }
    fn remember(&mut self) {
        self.typing = None;
        self.undo.push(self.f.clone());
        while self.undo.len() > 100
            || self.undo.len() > 1 && self.undo.iter().map(|x| x.doc.len()).sum::<usize>() > 400000
        {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.change()
    }
    fn replace(&mut self, all: bool) {
        if self.find.is_empty() {
            return;
        }
        if all {
            self.f.go(0, false)
        }
        if self.f.selected() != self.find && !self.f.find(&self.find) {
            self.status = "No matches".into();
            return;
        }
        self.remember();
        loop {
            self.f.insert(&self.replace);
            if !all {
                break;
            }
            let at = self.f.cursor;
            if !self.f.find(&self.find) || self.f.range().start < at {
                self.f.go(at, false);
                break;
            }
        }
    }
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        if self.locked && !matches!(msg, Ask(2) | Ask(0) | Confirm) {
            return Task::none();
        }
        if self.ask != 0 && !matches!(msg, Ask(0) | Confirm) {
            return Task::none();
        }
        if self.preview.is_some()
            && matches!(
                msg,
                Insert(_)
                    | Erase(_)
                    | Paste(_)
                    | DeleteWord(_)
                    | Span(..)
                    | ClearStyle
                    | All
                    | Go(..)
                    | Fmt(_)
                    | Check(_)
                    | Undo
                    | Redo
                    | Replace(_)
                    | Previous
                    | Grid(_)
                    | Find
                    | Table
                    | Link
                    | ImageClear
            )
        {
            return Task::none();
        }
        if !matches!(msg, Tick | Insert(_) | Erase(_)) {
            self.typing = None;
        }
        if matches!(
            msg,
            ClearStyle | Fmt(_) | Grid(_) | Table | Redo | Undo | Link | Path(1, Some(_))
        ) {
            self.refocus += 1;
        }
        if !matches!(msg, Tick | Menu(_) | Field(..) | Fmt(_) | ClearStyle | Zoom(_) | Grid(_)) {
            self.menu=0;
        }
        match msg {
            Context(i) if self.preview.is_none() && !self.focused()=>{
                if !self.f.range().contains(&i){
                    let range=self.f.doc.word_at(i);
                    self.f.go(range.start,false);
                    self.f.go(range.end,true);
                }
                self.rev+=1;
                self.menu=9;
            }
            CopySelection(cut) if !self.f.range().is_empty()=>{
                let copy=iced::clipboard::write(self.f.selected());
                if cut && self.preview.is_none(){return copy.chain(self.update(Insert(String::new())));}
                return copy;
            }
            Menu(i) => {
                self.menu=if self.menu==i {0} else {i};
                if self.tool<=2 { self.tool=0; }
            }
            Extra(a) => return self.extra_action(a),
            Tick => {
                if self.dirty && self.when.elapsed() >= Duration::from_secs(2) {
                    self.save();
                }
            }
            Save => {
                self.save();
            }
            Go(n, e) => {
                if e {
                    self.extra.folds.clear();
                }
                self.f.go(n, e);
                self.rev += 1
            }
            All => {
                self.f.go(0, false);
                self.f.go(self.f.doc.len(), true);
                self.rev += 1
            }
            Span(start, end) => {
                self.f.go(start, false);
                self.f.go(end, true);
                self.rev += 1
            }
            ClearStyle if !self.source => {
                self.remember();
                self.f.style = Style::default();
                let r = self.f.range();
                for atom in &mut self.f.doc.0[r] {
                    atom.style = Default::default()
                }
            }
            Paste(x) => {
                if !x.is_empty() {
                    self.remember();
                    self.f.insert(&x)
                }
            }
            Insert(x) => {
                let typing =
                    !x.is_empty() && !x.contains(['\t', '\n', '\r']) && x.chars().count() == 1;
                if typing {
                    self.group(0)
                } else {
                    self.remember()
                }
                self.f.insert(&x);
                self.typing = typing.then_some((0, self.f.cursor, Instant::now()));
            }
            Erase(back) | DeleteWord(back) => {
                let by_word = matches!(msg, DeleteWord(_));
                let i = self.f.cursor;
                let empty = self.f.range().is_empty();
                if empty && (back && i == 0 || !back && i == self.f.doc.len()) {
                    return Task::none();
                }
                let kind = if back { 1 } else { 2 };
                if empty && !by_word {
                    self.group(kind)
                } else {
                    self.remember()
                }
                if empty {
                    self.f.anchor = if by_word {
                        self.f.doc.jump(i, back)
                    } else if back {
                        i - 1
                    } else {
                        i + 1
                    }
                }
                self.f.insert("");
                self.typing = (empty && !by_word).then_some((kind, self.f.cursor, Instant::now()))
            }
            Fmt(x) if !self.source => {
                self.remember();
                self.f.format(x)
            }
            Check(i) if !self.source => {
                self.remember();
                self.f.go(i, false);
                let k = self.f.doc.block(i).kind;
                self.f.format(Format::Kind(if k == 6 { 7 } else { 6 }))
            }
            Grid(op) if !self.source => {
                let mut copy = self.f.clone();
                match copy.grid(op) {
                    Ok(()) => {
                        self.remember();
                        self.f = copy
                    }
                    Err(e) => self.status = e,
                }
            }
            Table if !self.source => {
                self.remember();
                let table = "Item\tValue\nName\tAmount\n";
                self.f.insert(&format!("\n{table}"));
                let end = self.f.cursor;
                self.f.go(end - table.chars().count(), false);
                self.f.go(end - 1, true);
                self.f.format(Format::Kind(9));
                self.f.go(end - table.chars().count(), false);
                self.f.go(self.f.cursor + 4, true)
            }
            ImageClear => return self.update(Fmt(Format::Image(String::new()))),
            Undo => {
                if let Some(f) = self.undo.pop() {
                    self.redo.push(std::mem::replace(&mut self.f, f));
                    self.change()
                }
            }
            Redo => {
                if let Some(f) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.f, f));
                    self.change()
                }
            }
            Tools(_) if self.focused() => {
                self.refocus += 1;
            }
            Tools(n) => {
                self.open_tool(n);
                self.rev += 1;
                self.tool = if n == self.tool { 0 } else { n };
                if self.tool == 2 {
                    self.url = self.f.style.link.clone()
                }
                if self.tool == 1 {
                    return text_input::focus("find");
                }
            }
            ToggleSide => self.side = !self.side,
            Zoom(n) => {
                self.zoom = self.zoom.saturating_add(i16::from(n)).clamp(60, 200);
                self.rev += 1
            }
            Field(k, x) => {
                match k {
                    0 => self.note_mut().title = x,
                    1 => {
                        self.choose_category(x);
                        return Task::none();
                    }
                    2 => self.note_mut().tags = x,
                    3 => self.query = x,
                    4 => {
                        self.find = x;
                        self.rev += 1
                    }
                    5 => self.replace = x,
                    _ => self.url = x,
                }
                if k < 3 {
                    self.change()
                }
            }
            Select(i) if i == self.book.active => {}
            Select(i) => {
                self.sync();
                self.book.active = i;
                self.activate();
                self.change()
            }
            New | Duplicate => {
                self.refocus += 1;
                self.sync();
                let mut n = Note::blank();
                if matches!(msg, Duplicate) {
                    n = self.note().clone();
                    n.title += " · Copy";
                    for a in &mut n.attachments {
                        if a.is_object() && a["nativeFile"] != true && a["owner"].is_null() {
                            a["owner"] = n.original["id"].clone()
                        }
                    }
                    n.original = serde_json::Value::Null;
                    n.archived = false;
                    n.pinned = false
                }
                if matches!(msg, New) {
                    if let Some(folder) = &self.extra.folder {
                        n.folder = folder.clone()
                    }
                    if let Some(category) = &self.extra.category {
                        n.category = category.clone()
                    }
                } else if !self.included(&n) {
                    self.extra.folder = None;
                    self.extra.category = None;
                }
                self.drop_placeholder();
                self.book.notes.push(n);
                self.book.active = self.book.notes.len() - 1;

                self.filter = "Active".into();
                self.query.clear();
                self.activate();
                self.change()
            }
            Sort(s) => self.sort = s,
            Filter(filter) => self.filter = filter,
            Archive => {
                self.note_mut().archived = !self.note().archived;
                self.filter = if self.note().archived {
                    "Archived"
                } else {
                    "Active"
                }
                .into();
                self.change()
            }
            Pin => {
                self.note_mut().pinned = !self.note().pinned;
                self.change()
            }
            Ask(a) => {
                self.pending_html = None;
                self.ask = a;
            }
            Confirm => {
                let a = self.ask;
                self.ask = 0;
                match a {
                    7 => {
                        if let Some((path, output, missing)) = self.pending_html.take() {
                            self.status = match store::atomic(&path, output.as_bytes()) {
                                Ok(()) => format!(
                                    "Exported {} with {missing} missing image(s).",
                                    path.display()
                                ),
                                Err(e) => format!("Could not export HTML. {e}"),
                            };
                        }
                    }
                    1 => {
                        self.extra.remove_tab(self.book.active);
                        self.book.notes.remove(self.book.active);
                        if self.book.notes.is_empty() {
                            self.book.notes.push(Note::blank())
                        }
                        self.book.active = self.book.active.min(self.book.notes.len() - 1);
                        self.activate();
                        self.change();
                        self.save();
                    }
                    #[cfg(test)]
                    2 if self._lock.is_some() => {
                        if self.dirty {
                            self.sync();
                            let path = self.dir.join(format!("unsaved-{}.json", store::id()));
                            if let Err(e) =
                                store::atomic(&path, &serde_json::to_vec(&self.book).unwrap())
                            {
                                self.status = e;
                                return Task::none();
                            }
                        }
                        match store::recover(&self.dir) {
                            Ok(b) => {
                                self.book = b;
                                self.dirty = false;
                                self.locked = false;
                                self.activate();
                                self.status = "Previous save restored".into()
                            }
                            Err(e) => self.status = format!("Recovery failed · {e}"),
                        }
                    }
                    3 => {
                        self.note_mut().source = None;
                        self.activate();
                        self.change()
                    }
                    4 => {
                        self.note_mut().doc = formats::markdown(&self.f.doc.text());
                        self.note_mut().source = None;
                        self.activate();
                        self.change()
                    }
                    6 if self.detach < self.note().attachments.len() => {
                        let i = self.detach;
                        self.note_mut().attachments.remove(i);
                        self.inspection = None;
                        self.change();
                        self.save();
                    }
                    #[cfg(test)]
                    5 if !self.native => match store::load(&self.dir.join("notes.json")) {
                        Ok(b) => {
                            self.book = b;
                            self.activate();
                            self.dirty = false;
                            self.status = "Reloaded".into()
                        }
                        Err(e) => self.status = e,
                    },
                    _ => {}
                }
            }
            Previous => {
                self.extra.folds.clear();
                let hits = self.f.matches(&self.find);
                if let Some(r) = hits
                    .iter()
                    .rev()
                    .find(|r| r.start < self.f.range().start)
                    .or_else(|| hits.last())
                {
                    self.f.go(r.start, false);
                    self.f.go(r.end, true)
                } else {
                    self.status = "No match".into()
                }
                self.rev += 1;
            }
            Find => {
                self.extra.folds.clear();
                if !self.f.find(&self.find) {
                    self.status = "No match".into()
                }
                self.rev += 1
            }
            Replace(all) => self.replace(all),
            Link if !self.source => {
                if !self.url.is_empty()
                    && !self.url.starts_with("https://")
                    && !self.url.starts_with("http://")
                {
                    self.status = "Use an http or https address".into()
                } else {
                    self.remember();
                    if self.f.range().is_empty() && !self.url.is_empty() {
                        let start = self.f.cursor;
                        self.f.insert(&self.url);
                        self.f.anchor = start
                    }
                    self.f.format(Format::Link(self.url.clone()))
                }
            }
            Visit => {
                let x = &self.f.style.link;
                if x.starts_with("https://") || x.starts_with("http://") {
                    self.status = "Link copied. The app stays offline.".into();
                    return iced::clipboard::write(x.clone());
                }
            }
            Source => {
                self.sync();
                self.note_mut().source = Some(formats::export(&self.note().doc, "md"));
                self.activate();
                self.change()
            }
            Preview => {
                self.preview = if self.preview.is_some() {
                    None
                } else {
                    Some(Frame::new(formats::markdown(&self.f.doc.text())))
                };
                self.rev += 1
            }
            Apply => self.ask = 4,
            CancelSource => self.ask = 3,
            Inspect(i) => {
                self.inspection = Some((i, self.inspect(i).unwrap_or_else(files::Preview::Text)))
            }
            Caption(i, x) => {
                if let Some(a) = self
                    .note_mut()
                    .attachments
                    .get_mut(i)
                    .filter(|a| a.is_object())
                {
                    a["caption"] = x.chars().take(300).collect::<String>().into();
                    self.change()
                }
            }
            Detach(i) => {
                self.detach = i;
                self.ask = 6
            }
            Picked(s, k, p) if s == self.session => {
                self.picking = false;
                return self.update(Path(k, p));
            }
            Dialog(k) => {
                if self.picking {
                    return Task::none();
                }
                self.picking = true;
                if self.tool == 3 {
                    self.tool = 0;
                }
                let session = self.session;
                let name = self.note().title.replace(['/', '\\'], "-");
                return Task::perform(
                    async move {
                        let d = rfd::AsyncFileDialog::new();
                        let picked = match k {
                            0 => {
                                d.add_filter(
                                    "Notes or Phase 8B notebook",
                                    &["txt", "md", "html", "htm", "json"],
                                )
                                .pick_file()
                                .await
                            }
                            1 => {
                                d.add_filter("Pictures", &["png", "jpg", "jpeg", "webp"])
                                    .pick_file()
                                    .await
                            }
                            6 | 7 => {
                                d.add_filter("PDF", &["pdf"])
                                    .set_file_name(format!("{name}.pdf"))
                                    .save_file()
                                    .await
                            }
                            5 => d.add_filter("Note files", files::EXT).pick_file().await,
                            _ => {
                                let ext = ["txt", "md", "html"][k as usize - 2];
                                d.set_file_name(format!("{name}.{ext}")).save_file().await
                            }
                        };
                        picked.map(|f| f.path().to_owned())
                    },
                    move |x| Picked(session, k, x),
                );
            }
            Path(k, Some(path)) => {
                if let Err(e) = self.file(k, path) {
                    self.status = e
                }
            }
            _ => {}
        }
        Task::none()
    }
    fn file(&mut self, k: u8, path: PathBuf) -> store::Res<()> {
        match k {
            6 | 7 => return self.export_pdf(&path, k == 7),
            5 => return self.attach(&path),
            0 => {
                if path.extension().is_some_and(|e| e == "json") {
                    return self.import_book(&path);
                }
                if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 4 * 1024 * 1024 {
                    return Err("Import limit is 4 MiB".into());
                }
                let x = String::from_utf8(
                    crate::data::bounded(&path, 4 << 20).map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?;
                let ext = path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase();
                if x.chars().take(500_000).count() >= 500_000 {
                    return Err("Import fewer than 500,000 characters per note.".into());
                }
                let mut n = Note::blank();
                n.title = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                n.doc = match ext.as_str() {
                    "md" => formats::markdown(&x),
                    "html" | "htm" => formats::html(&x),
                    _ => Doc::plain(&x),
                };
                if matches!(ext.as_str(), "html" | "htm" | "md") {
                    store::import_images(&self.dir, &path, &x, &mut n.doc, ext == "md")?
                }
                if path.file_name().is_some_and(|s| s == "sandbox-note.txt") {
                    if let Some((title, body)) = x.split_once('\n') {
                        n.title = title.trim().into();
                        n.doc = Doc::plain(body)
                    }
                }
                self.sync();
                self.drop_placeholder();
                self.book.notes.push(n);
                self.book.active = self.book.notes.len() - 1;
                self.activate();
                self.filter = "Active".into();
                self.query.clear();
                self.change();
                self.extra.folder = None;
                self.extra.category = None;
                self.status = "Imported a new copy. Check formatting and images.".into()
            }
            1 => {
                let id = store::add_image(&self.dir, &path)?;
                self.remember();
                if !self.f.doc.block(self.f.cursor).image.is_empty() {
                    self.f.go(self.f.doc.end(self.f.cursor), false);
                    self.f.insert("\n");
                }
                self.f.format(Format::Image(id))
            }
            _ => {
                if path
                    .parent()
                    .and_then(|x| x.canonicalize().ok())
                    .is_some_and(|x| {
                        x.starts_with(self.dir.canonicalize().unwrap_or_else(|_| self.dir.clone()))
                    })
                {
                    return Err("Choose an export location outside the notebook folder".into());
                }
                let ext = ["txt", "md", "html"][k as usize - 2];
                let doc = if self.source && ext == "html" {
                    formats::markdown(&self.f.doc.text())
                } else {
                    self.f.doc.clone()
                };
                let (output, missing) = if self.source && ext == "md" {
                    (doc.text(), 0)
                } else {
                    formats::export_from(&doc, ext, &self.dir)
                };
                if missing > 0 {
                    // Confirm the exact rendered snapshot without reopening unavailable files.
                    self.pending_html = Some((path, output, missing));
                    self.ask = 7;
                    return Ok(());
                }
                if ext == "md" {
                    let visual = if self.source {
                        formats::markdown(&doc.text())
                    } else {
                        doc.clone()
                    };
                    for (_, b) in visual.rows() {
                        if !b.image.is_empty() {
                            let dst = store::imgpath(path.parent().unwrap(), &b.image);
                            let data = crate::data::bounded(
                                &store::imgpath(&self.dir, &b.image),
                                25 << 20,
                            )
                            .map_err(|e| e.to_string())?;
                            if !dst.exists() {
                                store::atomic(&dst, &data)?
                            } else if crate::data::bounded(&dst, 25 << 20).ok() != Some(data) {
                                return Err("An exported image name already exists.".into());
                            }
                        }
                    }
                }
                store::atomic(&path, output.as_bytes())?;
                self.status = format!("Exported {}", path.display())
            }
        }
        Ok(())
    }
    #[cfg(test)]
    pub(crate) fn view(&self) -> Element<'_, Msg> {
        self.themed_view(false)
    }
    pub(crate) fn themed_view(&self, light: bool) -> Element<'_, Msg> {
        let n = self.note();
        let style = &self.f.style;
        let block = self.f.doc.block(self.f.cursor);
        let control = |name: &'static str, m: Msg, on: bool| {
            use iced::widget::tooltip;
            let tip = match &m {
                Fmt(Format::Bold) => "Bold · Ctrl+B",
                Fmt(Format::Italic) => "Italic · Ctrl+I",
                Fmt(Format::Underline) => "Underline · Ctrl+U",
                Fmt(Format::Strike) => "Strikethrough",
                Fmt(Format::Size(i)) => {
                    if *i > 0 {
                        "Increase font size"
                    } else {
                        "Decrease font size"
                    }
                }
                Zoom(i) => {
                    if *i > 0 {
                        "Zoom in"
                    } else {
                        "Zoom out"
                    }
                }
                ClearStyle => "Clear inline styles · Ctrl+Shift+B",
                Undo => "Undo · Ctrl+Z",
                Redo => "Redo · Ctrl+Y",
                WorkspaceSearch => "Search workspace · Ctrl+Shift+F",
                Tools(1) if name == "Find" => "Find and replace · Ctrl+F",
                Tools(2) if name == "Link" => "Edit link · Ctrl+K",
                Fmt(Format::Gap) => "Cycle paragraph spacing",
                Table => "Insert a two-column table",
                Dialog(0) => "Import text, Markdown, HTML or a Phase 8B notebook",
                Dialog(1) => "Copy a local image above this paragraph",
                Ask(2) => "Restore the previous set of notes",
                Replace(true) => "Replace all matches",
                Grid(model::Grid::Column) => "Insert a column on the right",
                Grid(model::Grid::Row) => "Insert a row below · Ctrl+Enter",
                Grid(model::Grid::RemoveRow) => "Delete this row",
                Grid(model::Grid::RemoveColumn) => "Delete this column",
                Source => "Edit a Markdown draft",
                _ => name,
            };
            let tip = if let Some((label, key)) = tip.split_once(" · Ctrl+") {
                if let Some(i) = extra::COMMANDS
                    .iter()
                    .position(|(_, d)| key.eq_ignore_ascii_case(d))
                {
                    format!("{label} · Ctrl+{}", self.key(i).to_uppercase())
                } else {
                    tip.to_string()
                }
            } else {
                tip.to_string()
            };
            let b = crate::keys::button(crate::typography::button_text(name).size(15))
                .on_press(m)
                .style(move |theme,status| {
                    let p=crate::appearance::palette(theme);
                    let hover=matches!(status,button::Status::Hovered|button::Status::Pressed);
                    button::Style{
                        text_color:if on {p.gold}else{p.ink},
                        background:Some(if hover || on {p.active}else{p.panel}.into()),
                        border:iced::Border{width:1.,color:if on || hover {p.gold}else{p.edge},radius:7.into()},
                        ..Default::default()
                    }
                })
                .padding([7, 9]);
            tooltip(
                b,
                text(if cfg!(target_os = "macos") {
                    tip.replace("Ctrl+", "Cmd+")
                } else {
                    tip
                })
                .size(14),
                tooltip::Position::Bottom,
            )
            .style(container::rounded_box)
            .gap(4)
            .padding(7)
            .snap_within_viewport(true)
        };
        let btn = |name, m| control(name, m, false);
        let active = control;
        let tag = |s: &'static str| text(s).size(13).style(crate::appearance::paint(GOLD));
        let input = |hint: &'static str, s: &str, k| {
            text_input(hint, s)
                .padding(8)
                .size(15)
                .on_input(move |x| Field(k, x))
        };
        let mut top = column![row![
            crate::typography::label("Notes").font(crate::typography::HEADING)
                .size(crate::typography::px(34)).style(crate::appearance::paint(GOLD)),
            horizontal_space(),
            text(if self.dirty {"Unsaved changes"} else {"Saved"}).style(crate::appearance::paint(MUTED))
        ].align_y(Alignment::Center),iced::widget::horizontal_rule(1),row![
            crate::keys::button(crate::typography::button_text("Dashboard").size(15))
                .padding([8, 15])
                .style(button::primary)
                .on_press(Home),
            btn(
                if self.side {
                    "Hide notes"
                } else {
                    "Show notes"
                },
                ToggleSide
            ),
            active("File",Menu(1),self.menu==1),
            active("Edit",Menu(2),self.menu==2),
            active("View",Menu(3),self.menu==3),
            active("Insert",Menu(4),self.menu==4),
            active("Format",Menu(5),self.menu==5),
            active("Tools",Menu(6),self.menu==6),
            active("Help",Menu(7),self.menu==7),
            crate::keys::button(crate::typography::button_text("Save"))
                .on_press(Save)
                .padding([6, 18])
        ]
        .align_y(Alignment::Center)
        .spacing(5).wrap()]
        .spacing(8);
        if self.locked && self.ask == 0 {
            return top
                .push(btn("Recovery", Ask(2)))
                .push(text(&self.status).style(crate::appearance::paint(GOLD)))
                .push(text(self.dir.display().to_string()))
                .padding(30)
                .into();
        }
        if self.ask != 0 {
            let question=match self.ask{7=>format!("Could not include {} embedded image(s). Export the HTML file without them?", self.pending_html.as_ref().map_or(0, |v| v.2)),6=>"Remove this attachment? Restore it from Settings → Recently Deleted for 30 days.".into(),1=>format!("Delete “{}”? Restore it from Settings → Recently Deleted for 30 days.",n.title),2=>"Restore the previous saved set of notes? Unsaved edits will be backed up separately. Other Command Center sections stay unchanged.".into(),3=>"Discard the Markdown draft and return to the original visual note?".into(),4=>"Apply Markdown to this note? Unsupported styles, blank lines and custom layouts may change. Duplicate first to keep both versions.".into(),_=>"Reload all notes from disk and discard unsaved edits?".into()};
            return container(
                column![
                    tag("ESO NOTES"),
                    text(question).size(23),
                    row![
                        crate::keys::button(crate::typography::button_text("Cancel")).on_press(Ask(0)),
                        crate::keys::button(crate::typography::button_text(if self.ask == 7 {
                            "Export without missing images"
                        } else {
                            "Confirm"
                        }))
                        .on_press(Confirm)
                        .style(button::danger)
                    ]
                    .spacing(14)
                ]
                .spacing(22)
                .max_width(560),
            )
            .center(Fill)
            .into();
        }
        if matches!(self.tool, 3 | 6 | 17) {
            return self.organize_dialog();
        }
        if self.tool >= 5 {
            return self.extra_view();
        }
        if self.extra.focus {
            let sheet: Element<'_, Msg> = Element::new(paper::Paper {
                folds: &self.extra.folds,
                keys: self.shortcuts(),
                spelling: if self.source {None}else{self.extra.spelling()},
                light,
                find: "",
                frame: &self.f,
                zoom: self.zoom as f32 / 100.,
                revision: self.rev,
                refocus: self.refocus,
                dir: &self.dir,
                preview: false,
            });
            return column![
                row![
                    text(n.title.clone()).size(19),
                    horizontal_space(),
                    btn("Save", Save),
                    btn("Search", WorkspaceSearch),
                    btn("Exit focus", Extra(extra::Action::ExitFocus))
                ]
                .align_y(Alignment::Center)
                .spacing(10),
                sheet,
                text(&self.status).size(14)
            ]
            .padding(18)
            .spacing(12)
            .height(Fill)
            .into();
        }
        let visual=!self.source;
        let a=extra::Action::WindowFocus;
        let menu=match self.menu {
            1=>vec![btn("New note",New),btn("Duplicate",Duplicate),btn("Attachments",Tools(4)),btn("Import",Dialog(0)),btn("Export",Tools(3)),btn("Print / PDF",Tools(15)),btn("History",Tools(11)),btn("Recovery",Ask(2))],
            2=>vec![btn("Undo",Undo),btn("Redo",Redo),btn("Find and replace",Tools(1)),btn("Select all",All),btn("Spelling",Tools(10))],
            3=>vec![btn("Focus in window",Extra(a)),btn("Full-screen writing",Extra(extra::Action::Focus)),btn("Outline",Tools(9)),btn("Statistics",Tools(13)),btn(if self.extra.compact(){"Show toolbar"}else{"Compact layout"},Extra(extra::Action::Compact)),btn(if self.extra.wide(){"Narrow sidebar"}else{"Widen sidebar"},Extra(extra::Action::Wide))],
            4 if visual=>vec![btn("Templates",Tools(7)),btn("Table",Table),btn("Link",Tools(2)),btn("Record or note",Tools(8)),btn("Image",Dialog(1)),btn("Divider",Fmt(Format::Kind(8))),btn("Date",Insert(self.extra.now().format("%Y-%m-%d").to_string())),btn("Time",Insert(self.extra.now().format("%H:%M").to_string()))],
            4=>vec![btn("Templates",Tools(7))],
            6=>vec![btn("Spelling",Tools(10)),btn(if self.extra.spelling().is_some(){"Disable live spelling"}else{"Enable live spelling"},Extra(extra::Action::SpellToggle)),btn("Templates",Tools(7)),btn("Shortcuts",Tools(12)),btn("All tools",Tools(5))],
            7=>vec![btn("Keyboard shortcuts",Tools(12)),btn("All tools",Tools(5))],
            _=>vec![],
        };
        if !menu.is_empty(){
            let mut line=row![].spacing(6);
            for item in menu {line=line.push(item);}
            top=top.push(line.wrap());
        }
        if self.menu==9 {
            let mut context=row![btn("Copy",CopySelection(false)),btn("Cut",CopySelection(true)),btn("Select all",All),btn("Close",Menu(9))].spacing(6);
            let range=self.f.range();
            if let Some(words)=self.extra.spelling().filter(|_|visual && range.len()<=40){
                if let Some((_,word))=extra::misspellings(&self.f.doc,words).into_iter().find(|(r,_)|*r==range){
                    for mut guess in extra::guesses(&word.to_ascii_lowercase()){
                        if word.chars().all(|c|c.is_uppercase()){guess.make_ascii_uppercase();}
                        else if word.starts_with(char::is_uppercase){guess[..1].make_ascii_uppercase();}
                        context=context.push(crate::keys::button(crate::typography::button_text(guess.clone()))
                            .on_press(Extra(extra::Action::Correct(range.start,range.end,guess))));
                    }
                    context=context.push(btn("Add to dictionary",Extra(extra::Action::AddWord(word))));
                }
            }
            top=top.push(context.wrap());
        }
        if self.menu==7 {
            top=top.push(text("Right-click a word or use Shift+F10 for corrections. Select text to style it. Format includes lists, spacing and colors. Use Properties to move or tag a note. Click the active menu again to close it.").size(14));
        }
        if self.menu==5 && !visual {top=top.push(text("Apply or discard the Markdown draft to use visual formatting."));}
        if self.extra.tabs.len() > 1 {
            top = top.push(self.tab_bar())
        }
        if self.tool == 4 {
            return top.push(self.files_view()).padding(14).height(Fill).into();
        }
        let mut content = row![].spacing(16);
        if self.side {
            let mut list = column![].spacing(5);
            let mut matches_count = 0usize;
            let mut any = false;
            let mut notes = self.book.notes.iter().enumerate().collect::<Vec<_>>();
            match self.sort.as_str() {
                "Title" => notes.sort_by_key(|(_, n)| n.title.to_lowercase()),
                "Category" => {
                    notes.sort_by_key(|(_, n)| (n.category.to_lowercase(), n.title.to_lowercase()))
                }
                "Recent" => notes.sort_by_key(|(_, n)| {
                    std::cmp::Reverse(n.original["updatedAt"].as_str().unwrap_or("").to_string())
                }),
                _ => {}
            }
            notes.sort_by_key(|(_, n)| !n.pinned);
            let q = self.query.to_lowercase();
            for (i, item) in notes {
                if !self.included(item) {
                    continue;
                }
                if match self.filter.as_str() {
                    "Archived" => !item.archived,
                    "Pinned" => !item.pinned || item.archived,
                    "Active" => item.archived,
                    _ => false,
                } {
                    continue;
                }
                if !q.is_empty()
                    && !format!(
                        "{} {} {} {}",
                        item.title,
                        item.category,
                        item.tags,
                        if i == self.book.active {
                            self.f.doc.text()
                        } else {
                            item.doc.text()
                        }
                    )
                    .to_lowercase()
                    .contains(&q)
                {
                    continue;
                }
                any = true;
                matches_count += 1;
                let line = column![
                    crate::typography::button_text(if item.title.is_empty() {
                        "Untitled"
                    } else {
                        &item.title
                    })
                    .size(crate::typography::px(16)),
                    crate::typography::label(format!(
                        "{}{}",
                        if item.pinned { "Pinned  ·  " } else { "" },
                        item.category
                    ))
                    .size(crate::typography::px(14))
                ]
                .spacing(4);
                list = list.push(
                    crate::keys::button(line)
                        .style(if i == self.book.active {
                            button::primary
                        } else {
                            button::text
                        })
                        .on_press(Select(i))
                        .width(Fill)
                        .padding(10),
                )
            }
            if !any {
                list = list
                    .push(crate::typography::label("No notes match these filters.").style(crate::appearance::paint(MUTED)))
                    .push(btn("Clear filters", Extra(extra::Action::ResetFilters)))
            }
            let mut cats = self.categories();
            cats.insert(0, Choice::AllCategories);
            let mut locations = vec![Browse(None)];
            locations.extend(self.locations().into_iter().map(|x| Browse(Some(x.0))));
            let side = column![
                row![
                    crate::typography::label("Notebook").font(crate::typography::HEADING).size(crate::typography::px(25)),
                    horizontal_space(),
                    crate::keys::button(crate::typography::button_text("+ New")).on_press(New)
                ]
                .align_y(Alignment::Center),
                input("Search notes and tags", &self.query, 3),
                crate::keys::picker(
                    cats,
                    Some(
                        self.extra
                            .category
                            .clone()
                            .map(Choice::Name)
                            .unwrap_or(Choice::AllCategories)
                    ),
                    |c| Extra(extra::Action::Category(match c {
                        Choice::Name(x) => Some(x),
                        _ => None,
                    }))
                )
                .width(Fill)
                .padding(7),
                crate::keys::picker(locations, Some(Browse(self.extra.folder.clone())), |b| {
                    Extra(extra::Action::Folder(b.0))
                })
                .width(Fill)
                .padding(7),
                crate::keys::picker(
                    ["Active", "Pinned", "Archived", "All notes"].map(String::from),
                    Some(self.filter.clone()),
                    Filter
                )
                .width(Fill)
                .padding(7),
                crate::keys::picker(
                    ["Manual", "Recent", "Title", "Category"].map(String::from),
                    Some(self.sort.clone()),
                    Sort
                )
                .width(Fill)
                .padding(7),
                crate::typography::label(format!("{} of {} notes", matches_count, self.book.notes.len()))
                    .size(crate::typography::px(13)).style(crate::appearance::paint(MUTED)),
                scrollable(list).height(Fill),
                row![btn("Duplicate", Duplicate), btn("Delete", Ask(1))].spacing(8).wrap()
            ]
            .spacing(12);
            content = content.push(
                container(side)
                    .padding(12)
                    .height(Fill)
                    .width(if self.extra.wide(){300}else{238})
                    .style(|theme| container::background(crate::appearance::palette(theme).panel)),
            )
        }
        let mut categories = self.categories();
        categories.push(Choice::Create);
        let mut page = column![
            row![
                text_input("Untitled", &n.title)
                    .font(crate::typography::HEADING)
                    .size(crate::typography::px(27))
                    .padding(9)
                    .on_input(|x| Field(0, x)),
                active("Properties",Menu(8),self.menu==8),
                btn("Find", Tools(1)),
                btn("Undo", Undo),
                btn("Redo", Redo)
            ].spacing(6).align_y(Alignment::Center)
        ].spacing(8);
        if self.menu==8 {
            page=page.push(row![
                btn(if n.archived { "Restore" } else { "Archive" }, Archive),
                active(if n.pinned { "Unpin" } else { "Pin" }, Pin, n.pinned),
                btn("Move…",Tools(6)),btn("Attachments",Tools(4)),
                text(format!("{} files · {}",n.attachments.len(),if n.folder.is_empty(){"No folder"}else{&n.folder})).size(14)
            ].spacing(6).align_y(Alignment::Center).wrap()).push(row![
                tag("Category"),
                crate::keys::picker(
                    categories,
                    Some(Choice::Name(n.category.clone())),
                    |c| match c {
                        Choice::Name(x) => Field(1, x),
                        _ => Tools(17),
                    }
                )
                .padding(8)
                .width(185),
                input("Tags, separated by commas", &n.tags, 2)
            ]
            .spacing(9)
            .align_y(Alignment::Center));
        }
        if self.source {
            page = page.push(
                row![
                    tag("MARKDOWN"),
                    btn(
                        if self.preview.is_some() {
                            "Edit source"
                        } else {
                            "Preview"
                        },
                        Preview
                    ),
                    btn("Apply", Apply),
                    btn("Discard draft", CancelSource)
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
        } else {
            let picker = |items: &'static [&'static str], current: u8, k: u8| {
                crate::keys::picker(items, Some(items[current as usize]), move |s| {
                    let i = items.iter().position(|x| *x == s).unwrap() as u8;
                    Fmt(match k {
                        0 => Format::Font(i),
                        1 => Format::Color(i),
                        2 => Format::Kind(i),
                        4 => Format::Highlight(i),
                        5 => Format::ImageAlign(i),
                        _ => Format::Align(i),
                    })
                })
                .padding(7)
                .text_size(14)
            };
            if !self.extra.compact() || self.menu==5 {page = page
                .push(
                    row![
                        picker(&BLOCKS, block.kind, 2),
                        picker(&FONTS, style.font, 0),
                        btn("-", Fmt(Format::Size(-1))),
                        text(style.size.to_string()).size(14),
                        btn("+", Fmt(Format::Size(1))),
                        active("B", Fmt(Format::Bold), style.bold),
                        active("I", Fmt(Format::Italic), style.italic),
                        active("U", Fmt(Format::Underline), style.underline),
                        active("S", Fmt(Format::Strike), style.strike),
                        active("Checklist",Fmt(Format::Kind(if matches!(block.kind,6|7){0}else{6})),matches!(block.kind,6|7))
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .wrap(),
                )
                ;}
            if self.menu==5 {
                page=page.push(
                    row![
                        picker(&COLORS, style.color, 1),
                        picker(&["Left", "Center", "Right"], block.align, 3),
                        picker(&MARKS, style.highlight, 4),
                        active(
                            "Numbered",
                            Fmt(Format::Kind(if block.kind == 5 { 0 } else { 5 })),
                            block.kind == 5
                        ),
                        btn("Outdent", Fmt(Format::Indent(-1))),
                        btn("Indent", Fmt(Format::Indent(1))),
                        btn("Spacing", Fmt(Format::Gap)),
                        btn("Clear style", ClearStyle),
                        btn("Markdown", Source)
                    ]
                    .spacing(6)
                    .wrap(),
                );}
        }
        if !self.source && block.kind == 9 {
            page = page.push(
                row![
                    tag("TABLE"),
                    btn("Add row",Grid(model::Grid::Row)),
                    btn("Remove row", Grid(model::Grid::RemoveRow)),
                    btn("Add column", Grid(model::Grid::Column)),
                    btn("Remove column", Grid(model::Grid::RemoveColumn))
                ]
                .align_y(Alignment::Center)
                .spacing(6)
                .wrap(),
            )
        }
        if !self.source && !block.image.is_empty() {
            page=page.push(btn("Remove image",ImageClear));
            let widths = ["Auto", "25%", "50%", "75%", "100%"];
            page = page.push(
                row![
                    tag("IMAGE"),
                    crate::keys::picker(
                        widths,
                        Some(widths[(block.image_width / 25).min(4) as usize]),
                        move |x| Fmt(Format::ImageWidth(
                            (widths.iter().position(|w| *w == x).unwrap() * 25) as u8
                        ))
                    )
                    .text_size(14)
                    .padding(7),
                    btn("Left", Fmt(Format::ImageAlign(0))),
                    btn("Center", Fmt(Format::ImageAlign(1))),
                    btn("Right", Fmt(Format::ImageAlign(2)))
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
        }
        match self.tool {
            1 => {
                page = page.push(
                    row![
                        input("Find", &self.find, 4).id("find").on_submit(Find),
                        input("Replace with", &self.replace, 5),
                        text({
                            let hits = self.f.matches(&self.find);
                            let at = hits
                                .iter()
                                .position(|r| *r == self.f.range())
                                .map_or(0, |i| i + 1);
                            format!("{at}/{}", hits.len())
                        })
                        .size(14)
                        .style(crate::appearance::paint(GOLD)),
                        btn("Results", Tools(14)),
                        btn("Prev", Previous),
                        btn("Next", Find),
                        btn("Replace", Replace(false)),
                        btn("All", Replace(true)),
                        btn("Close", Tools(1))
                    ]
                    .spacing(6)
                    .wrap(),
                )
            }
            2 => {
                page = page.push(
                    row![
                        input("https://…", &self.url, 6),
                        btn("Internal", Tools(8)),
                        btn("Apply link", Link),
                        btn("Copy link", Visit),
                        btn("Close", Tools(2))
                    ]
                    .spacing(6),
                )
            }
            _ => {}
        }
        let sheet: Element<'_, Msg> = Element::new(paper::Paper {
            folds: &self.extra.folds,
            keys: self.shortcuts(),
                spelling: if self.source {None}else{self.extra.spelling()},
            light,
            find: if self.tool == 1 { &self.find } else { "" },
            frame: self.preview.as_ref().unwrap_or(&self.f),
            zoom: self.zoom as f32 / 100.,
            revision: self.rev,
            refocus: self.refocus,
            dir: &self.dir,
            preview: self.preview.is_some(),
        });
        let mut stats = format!(
            "{} words   ·   {} characters",
            self.f.doc.text().split_whitespace().count(),
            self.f.doc.len()
        );
        let (done, total) = extra::progress(&self.f.doc);
        if total > 0 {
            stats.push_str(&format!(
                "   ·   {done}/{total} checked ({}%)",
                done * 100 / total
            ))
        }
        if !self.extra.folds.is_empty() {
            page = page.push(btn("Expand folded sections", Extra(extra::Action::Expand)))
        }
        page = page.push(sheet).push(
            row![
                crate::keys::button(text(stats).size(14)).style(button::text).on_press(Tools(13)),
                text(if self.f.range().is_empty() {
                    String::new()
                } else {
                    format!(" ·  {} selected", self.f.range().len())
                })
                .size(13)
                .style(crate::appearance::paint(GOLD)),
                horizontal_space(),
                btn("-", Zoom(-5)),
                text(format!("{}%", self.zoom)).size(14),
                btn("+", Zoom(5))
            ]
            .align_y(Alignment::Center)
            .spacing(8),
        );
        top = top
            .push(content.push(page.width(Fill).height(Fill)).height(Fill))
            .push(
                text(&self.status)
                    .size(14)
                    .style(crate::appearance::paint(if self.dirty {
                        GOLD
                    } else {
                        SAGE
                    })),
            );
        top.padding(14).width(Fill).height(Fill).into()
    }
}
#[cfg(test)]
mod tests;

pub(crate) fn validate_backup(v: &serde_json::Value) -> Result<(), String> {
    extra::validate(v)?;
    bridge::book(&v["notes"], "").map(|_| ())
}
