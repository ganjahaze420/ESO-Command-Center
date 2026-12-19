use serde::{Deserialize, Serialize};
use std::{ops::Range, sync::Arc};
use unicode_segmentation::UnicodeSegmentation;
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub font: u8,
    pub size: u8,
    pub color: u8,
    #[serde(default)]
    pub highlight: u8,
    pub link: String,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            bold: false,
            italic: false,
            underline: false,
            strike: false,
            font: 0,
            size: 17,
            color: 0,
            highlight: 0,
            link: String::new(),
        }
    }
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Block {
    pub kind: u8,
    pub align: u8,
    pub indent: u8,
    pub gap: u8,
    pub image: String,
    #[serde(default)]
    pub image_width: u8,
    #[serde(default)]
    pub image_align: u8,
}
pub const BLOCKS: [&str; 10] = [
    "Paragraph",
    "Heading 1",
    "Heading 2",
    "Heading 3",
    "Bullets",
    "Numbered",
    "Checklist",
    "Checked",
    "Divider",
    "Table row",
];
pub const FONTS: [&str; 3] = ["Sans", "Serif", "Mono"];
pub const COLORS: [&str; 10] = [
    "Parchment",
    "Gold",
    "Sage",
    "Sky",
    "Rose",
    "Lilac",
    "Teal",
    "Apricot",
    "Silver",
    "White",
];
pub const HEX: [u32; 10] = [
    0xebe4d1, 0xe0b56b, 0xa7c481, 0x83caf2, 0xf59994, 0xcda6ff, 0x71e0ca, 0xffbe88, 0xb0bec5,
    0xffffff,
];
pub const MARKS: [&str; 6] = ["No highlight", "Amber", "Moss", "Ocean", "Berry", "Violet"];
pub const MARK_HEX: [u32; 6] = [0, 0x73501f, 0x405623, 0x264c61, 0x663641, 0x503862];
#[derive(Clone, PartialEq, Debug)]
pub struct Atom {
    pub s: String,
    pub style: Arc<Style>,
    pub end: Option<Block>,
}
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Doc(pub Vec<Atom>);
#[derive(Serialize, Deserialize)]
struct Run(String, Style, Option<Block>);
impl Serialize for Doc {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut out: Vec<Run> = vec![];
        for a in &self.0 {
            if let Some(r) = out.last_mut() {
                if r.1 == *a.style && r.2.is_none() && a.end.is_none() {
                    r.0 += &a.s;
                    continue;
                }
            }
            out.push(Run(a.s.clone(), (*a.style).clone(), a.end.clone()))
        }
        out.serialize(s)
    }
}
impl<'de> Deserialize<'de> for Doc {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let mut out = vec![];
        for Run(s, fmt, end) in Vec::<Run>::deserialize(d)? {
            if fmt.font >= 3
                || fmt.color as usize >= HEX.len()
                || fmt.highlight as usize >= MARK_HEX.len()
                || !(8..=72).contains(&fmt.size)
                || end.as_ref().is_some_and(|b| {
                    b.kind >= 10
                        || b.image_align > 2
                        || b.image_width > 100
                        || b.align > 2
                        || b.indent > 8
                        || b.gap > 4
                        || !b
                            .image
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || c == b'_')
                })
                || s.contains('\n') != end.is_some()
                || end.is_some() && s != "\n"
            {
                return Err(D::Error::custom("Invalid note formatting"));
            }
            let style = Arc::new(fmt);
            for g in s.graphemes(true) {
                if out.len() >= 500_000 {
                    return Err(D::Error::custom("Note exceeds 500,000 characters"));
                }
                out.push(Atom {
                    s: g.into(),
                    style: style.clone(),
                    end: end.clone(),
                })
            }
        }
        if out.last().is_none_or(|a| a.end.is_none()) {
            return Err(D::Error::custom("Incomplete document"));
        }
        Ok(Doc(out))
    }
}
pub fn atoms(s: &str, style: &Style, block: &Block) -> Vec<Atom> {
    let fmt = Arc::new(style.clone());
    s.replace("\r\n", "\n")
        .replace('\r', "\n")
        .graphemes(true)
        .map(|g| Atom {
            s: g.into(),
            style: fmt.clone(),
            end: (g == "\n").then(|| block.clone()),
        })
        .collect()
}
impl Doc {
    pub fn plain(x: &str) -> Self {
        Self(atoms(
            &format!("{x}\n"),
            &Style::default(),
            &Block::default(),
        ))
    }
    pub fn len(&self) -> usize {
        self.0.len() - 1
    }
    pub fn text(&self) -> String {
        string(&self.0[..self.len()])
    }
    pub fn end(&self, i: usize) -> usize {
        self.0[i..].iter().position(|a| a.end.is_some()).unwrap() + i
    }
    pub fn start(&self, i: usize) -> usize {
        self.0[..i]
            .iter()
            .rposition(|a| a.end.is_some())
            .map_or(0, |i| i + 1)
    }
    pub fn block(&self, i: usize) -> &Block {
        self.0[self.end(i)].end.as_ref().unwrap()
    }
    pub fn rows(&self) -> impl Iterator<Item = (&[Atom], &Block)> {
        self.0
            .split_inclusive(|a| a.end.is_some())
            .map(|r| (&r[..r.len() - 1], r.last().unwrap().end.as_ref().unwrap()))
    }
}
pub fn string(a: &[Atom]) -> String {
    a.iter().map(|g| g.s.as_str()).collect()
}
#[derive(Clone, Debug)]
pub enum Format {
    Bold,
    Italic,
    Underline,
    Strike,
    Font(u8),
    Size(i8),
    Color(u8),
    Highlight(u8),
    ImageWidth(u8),
    ImageAlign(u8),
    Link(String),
    Kind(u8),
    Align(u8),
    Indent(i8),
    Gap,
    Image(String),
}
#[derive(Clone)]
pub struct Frame {
    pub doc: Doc,
    pub cursor: usize,
    pub anchor: usize,
    pub style: Style,
}
impl Frame {
    pub fn new(doc: Doc) -> Self {
        let style = (*doc.0[0].style).clone();
        Self {
            doc,
            cursor: 0,
            anchor: 0,
            style,
        }
    }
    pub fn range(&self) -> Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }
    pub fn selected(&self) -> String {
        string(&self.doc.0[self.range()])
    }
    pub fn go(&mut self, pos: usize, extend: bool) {
        self.cursor = pos.min(self.doc.len());
        if !extend {
            self.anchor = self.cursor
        }
        let i = self.range().start;
        let before = i > 0 && self.doc.0[i - 1].end.is_none() && self.range().is_empty();
        self.style = (*self.doc.0[i - usize::from(before)].style).clone()
    }
    pub fn insert(&mut self, x: &str) {
        let r = self.range();
        let mut block = self.doc.block(r.start).clone();
        let mut input = atoms(x, &self.style, &block);
        let at = r.start + input.len();
        if x == "\n" {
            let i = self.doc.end(r.end);
            if (4..=7).contains(&block.kind) && self.doc.start(r.start) == i {
                self.doc.0[i].end = Some(Block::default());
                return;
            }
            block.image.clear();
            if matches!(block.kind, 1..=3 | 8) {
                block.kind = 0
            } else if block.kind == 7 {
                block.kind = 6
            }
            self.doc.0[i].end = Some(block)
        } else if x.contains('\n') {
            for a in &mut input {
                if let Some(b) = &mut a.end {
                    b.image.clear()
                }
            }
        }
        self.doc.0.splice(r, input);
        self.cursor = at;
        self.anchor = at;
        // Rejoin a combining mark or a joined emoji entered in separate key events.
        if at >= 2 && self.doc.0[at - 2..at].iter().all(|a| a.end.is_none()) {
            let pair = string(&self.doc.0[at - 2..at]);
            if pair.graphemes(true).count() == 1 {
                self.doc.0[at - 2].s = pair;
                self.doc.0.remove(at - 1);
                self.cursor -= 1;
                self.anchor = self.cursor
            }
        }
    }
    pub fn format(&mut self, f: Format) {
        use Format::*;
        let r = self.range();
        let orig = self.style.clone();
        if matches!(
            f,
            Kind(_) | Align(_) | Indent(_) | Gap | Image(_) | ImageWidth(_) | ImageAlign(_)
        ) {
            let end = self.doc.end(if r.is_empty() { r.end } else { r.end - 1 });
            for a in &mut self.doc.0[r.start..=end] {
                if let Some(b) = &mut a.end {
                    match &f {
                        Kind(n) => b.kind = *n,
                        Align(n) => b.align = *n,
                        Indent(n) => b.indent = b.indent.saturating_add_signed(*n).min(8),
                        Gap => b.gap = (b.gap + 1) % 5,
                        Image(x) => {
                            b.image = x.clone();
                            b.image_width = 0;
                            b.image_align = 0
                        }
                        ImageWidth(n) => b.image_width = *n,
                        ImageAlign(n) => b.image_align = *n,
                        _ => {}
                    }
                }
            }
            return;
        }
        let apply = |s: &mut Style| match &f {
            Bold => s.bold = !orig.bold,
            Italic => s.italic = !orig.italic,
            Underline => s.underline = !orig.underline,
            Strike => s.strike = !orig.strike,
            Font(n) => s.font = *n,
            Size(n) => s.size = s.size.saturating_add_signed(*n).clamp(8, 72),
            Color(n) => s.color = *n,
            Highlight(n) => s.highlight = *n,
            Link(url) => s.link = url.clone(),
            _ => {}
        };
        apply(&mut self.style);
        for a in &mut self.doc.0[r] {
            apply(Arc::make_mut(&mut a.style))
        }
    }
    pub fn find(&mut self, x: &str) -> bool {
        if x.is_empty() {
            return false;
        }
        let pat: Vec<_> = x.graphemes(true).collect();
        let start = self.range().end;
        let n = pat.len();
        for i in (start..self.doc.len()).chain(0..start) {
            if i + n <= self.doc.len()
                && self.doc.0[i..i + n]
                    .iter()
                    .map(|g| g.s.as_str())
                    .eq(pat.iter().copied())
            {
                self.go(i, false);
                self.go(i + n, true);
                return true;
            }
        }
        false
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Note {
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub attachments: Vec<serde_json::Value>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub original: serde_json::Value,
    #[serde(default)]
    pub source: Option<String>,
    pub title: String,
    pub category: String,
    pub tags: String,
    pub pinned: bool,
    pub doc: Doc,
}
impl Note {
    pub fn blank() -> Self {
        Self {
            folder: String::new(),
            attachments: vec![],
            archived: false,
            original: serde_json::Value::Null,
            source: None,
            title: "Untitled".into(),
            category: "General".into(),
            tags: String::new(),
            pinned: false,
            doc: Doc::plain(""),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Book {
    pub notes: Vec<Note>,
    pub active: usize,
}
impl Default for Book {
    fn default() -> Self {
        let mut n = Note::blank();
        n.title = "Warden · Frost build".into();
        n.doc=super::formats::markdown("# Warden Frost Build\nTesting objectives\n- [ ] Evaluate companion healing\n- [ ] Measure frost damage\n- [ ] Compare defensive buffs\n\n## Equipment\nTelvanni Efficiency + Frostbite");
        Self {
            notes: vec![n],
            active: 0,
        }
    }
}

impl Doc {
    // Iced reports UTF-8 byte offsets. Document selections count grapheme clusters.
    fn words(&self) -> Vec<(Range<usize>, bool)> {
        let text = self.text();
        let mut offsets = vec![0];
        for g in &self.0[..self.len()] {
            offsets.push(offsets.last().unwrap() + g.s.len())
        }
        text.split_word_bound_indices()
            .filter_map(|(i, x)| {
                let start = offsets.partition_point(|b| *b < i);
                let end = offsets.partition_point(|b| *b < i + x.len());
                (start < end).then_some((
                    start..end,
                    !x.trim().is_empty()
                        && (x.unicode_words().next().is_some()
                            || x.chars().any(|c| !c.is_ascii_punctuation())),
                ))
            })
            .collect()
    }
    pub fn word_at(&self, i: usize) -> Range<usize> {
        let i = i.min(self.len());
        if self.0[i].end.is_some() && i == self.start(i) {
            return i..i;
        }
        let at = if i > 0 && self.0[i].end.is_some() {
            i - 1
        } else {
            i
        };
        self.words()
            .into_iter()
            .find(|(r, _)| r.contains(&at))
            .map_or(i..i, |x| x.0)
    }
    pub fn jump(&self, i: usize, back: bool) -> usize {
        let mut starts = self
            .words()
            .into_iter()
            .filter(|(_, word)| *word)
            .map(|(r, _)| r.start);
        if back {
            starts.rfind(|n| *n < i).unwrap_or(0)
        } else {
            starts.find(|n| *n > i).unwrap_or(self.len())
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Grid {
    Row,
    Column,
    RemoveRow,
    RemoveColumn,
}

impl Frame {
    pub fn matches(&self, query: &str) -> Vec<Range<usize>> {
        if query.is_empty() {
            return vec![];
        }
        // Match only complete graphemes, including combining marks and emoji.
        let text = self.doc.text();
        let mut offsets = vec![0];
        for a in &self.doc.0[..self.doc.len()] {
            offsets.push(offsets.last().unwrap() + a.s.len())
        }
        text.match_indices(query)
            .filter_map(|(i, _)| {
                Some(
                    offsets.binary_search(&i).ok()?
                        ..offsets.binary_search(&(i + query.len())).ok()?,
                )
            })
            .collect()
    }
    pub fn grid(&mut self, op: Grid) -> Result<(), String> {
        use Grid::*;
        let cursor = self.cursor;
        if self.doc.block(cursor).kind != 9 {
            return Err("Click inside a table first.".into());
        }
        let here = self.doc.start(cursor);
        let col = self.doc.0[here..cursor]
            .iter()
            .filter(|a| a.s == "\t")
            .count();
        let mut top = here;
        while top > 0 && self.doc.block(top - 1).kind == 9 {
            top = self.doc.start(top - 1)
        }
        let mut bottom = top;
        let mut rows = vec![];
        let mut current = 0;
        while bottom <= self.doc.len() && self.doc.block(bottom).kind == 9 {
            if bottom == here {
                current = rows.len()
            }
            let end = self.doc.end(bottom);
            let cells: Vec<Vec<Atom>> = self.doc.0[bottom..end]
                .split(|a| a.s == "\t")
                .map(|s| s.to_vec())
                .collect();
            rows.push((cells, self.doc.0[end].clone()));
            bottom = end + 1;
        }
        let width = rows.iter().map(|r| r.0.len()).max().unwrap();
        if matches!(op, Column) && width >= 10 {
            return Err("This table already has ten columns.".into());
        }
        if matches!(op, RemoveColumn) && width == 1 {
            return Err("Use Remove row to delete the last cell.".into());
        }
        for (cells, _) in &mut rows {
            cells.resize_with(width, Vec::new)
        }
        match op {
            Row => {
                let mut end = rows[current].1.clone();
                end.end.as_mut().unwrap().image.clear();
                current += 1;
                rows.insert(current, (vec![vec![]; width], end))
            }
            RemoveRow => {
                rows.remove(current);
                current = current.min(rows.len().saturating_sub(1))
            }
            Column => {
                for (cells, _) in &mut rows {
                    cells.insert(col + 1, vec![])
                }
            }
            RemoveColumn => {
                for (cells, _) in &mut rows {
                    cells.remove(col);
                }
            }
        }
        let mut out = vec![];
        let mut target = top;
        for (i, (cells, end)) in rows.into_iter().enumerate() {
            let goal = (col + usize::from(matches!(op, Column))).min(cells.len() - 1);
            for (j, cell) in cells.into_iter().enumerate() {
                if j != 0 {
                    out.push(Atom {
                        s: "\t".into(),
                        style: Default::default(),
                        end: None,
                    })
                }
                if i == current && j == goal {
                    target = top + out.len()
                }
                out.extend(cell)
            }
            out.push(end)
        }
        self.doc.0.splice(top..bottom, out);
        if self.doc.0.is_empty() {
            self.doc = Doc::plain("")
        }
        self.go(target, false);
        Ok(())
    }
}

#[derive(Default)]
pub struct Numbering {
    levels: [usize; 9],
}
impl Numbering {
    pub fn prefix(&mut self, b: &Block) -> String {
        if b.kind != 5 {
            self.levels = [0; 9];
            return String::new();
        }
        let depth = usize::from(b.indent.min(8));
        self.levels[depth + 1..].fill(0);
        self.levels[depth] += 1;
        self.levels[..=depth]
            .iter()
            .filter(|n| **n != 0)
            .map(|n| format!("{n}."))
            .collect::<String>()
            + " "
    }
}
