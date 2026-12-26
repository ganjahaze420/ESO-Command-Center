use super::{model::*, store, Msg, GOLD, INK, SAGE};
use iced::{
    advanced::{
        clipboard,
        image::{self, Renderer as _},
        layout, mouse, renderer,
        text::{self, Paragraph, Renderer as _},
        widget::{tree, Tree},
        Clipboard, Layout, Renderer as _, Shell, Widget,
    },
    alignment, event,
    keyboard::{self, key::Named, Key},
    Color, Event, Font, Length, Point, Rectangle, Renderer, Size, Theme, Vector,
};
type P = <Renderer as text::Renderer>::Paragraph;
pub struct Paper<'a> {
    pub spelling: Option<&'a std::collections::BTreeSet<String>>,
    pub folds: &'a std::collections::BTreeSet<usize>,
    pub keys: &'a std::collections::BTreeMap<usize, String>,
    pub light: bool,
    pub refocus: u64,
    pub dir: &'a std::path::Path,
    pub frame: &'a Frame,
    pub find: &'a str,
    pub zoom: f32,
    pub revision: u64,
    pub preview: bool,
}
struct Part {
    p: P,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    first: usize,
    last: usize,
    bytes: Vec<usize>,
    prefix: f32,
    check: bool,
    grid: bool,
    marks: Vec<(Rectangle, Color)>,
    print_breaks: Vec<f32>,
}
#[derive(Default)]
struct State {
    light: bool,
    parts: Vec<Part>,
    cached: std::collections::HashMap<std::path::PathBuf, (u32, u32, image::Handle)>,
    pictures: Vec<(image::Handle, Rectangle)>,
    caret: Rectangle,
    drag: bool,
    shift: bool,
    command: bool,
    click: Option<mouse::Click>,
    drag_span: Option<(usize, usize, bool)>,
    preferred_x: Option<f32>,
    focus: bool,
    scroll: f32,
    height: f32,
    rev: Option<u64>,
    refocus: u64,
    viewport_h: f32,
    width: f32,
}
fn quad(renderer: &mut Renderer, r: Rectangle, color: Color) {
    renderer.fill_quad(
        renderer::Quad {
            bounds: r,
            ..Default::default()
        },
        color,
    )
}
fn rgb(x: u32) -> Color {
    Color::from_rgb8((x >> 16) as u8, (x >> 8) as u8, x as u8)
}
fn line(x: f32, y: f32, w: f32, h: f32) -> Rectangle {
    Rectangle {
        x,
        y,
        width: w,
        height: h,
    }
}
fn font(s: &Style, heading: bool) -> Font {
    Font {
        family: match s.font {
            1 => crate::typography::HEADING.family,
            2 => crate::typography::MONO.family,
            _ if heading => crate::typography::HEADING.family,
            _ => crate::typography::BODY.family,
        },
        weight: if s.bold || heading {
            iced::font::Weight::Bold
        } else {
            crate::typography::BODY.weight
        },
        style: if s.italic {
            iced::font::Style::Italic
        } else {
            iced::font::Style::Normal
        },
        ..Font::DEFAULT
    }
}
impl State {
    fn build(&mut self, editor: &Paper, size: Size) {
        if self.refocus != editor.refocus {
            self.focus = true;
            self.refocus = editor.refocus
        }
        if self.light == editor.light
            && self.rev == Some(editor.revision)
            && self.width == size.width
            && self.viewport_h == size.height
        {
            return;
        }
        self.light = editor.light;
        let marker = if editor.light { rgb(0x00577e) } else { SAGE };
        self.viewport_h = size.height;
        let f = editor.frame;
        let z = editor.zoom;
        let selection = f.range();
        let mut hits = vec![false; f.doc.len() + 1];
        for r in f.matches(editor.find) {
            hits[r].fill(true)
        }
        let mut flagged=vec![false;hits.len()];
        if let Some(custom)=editor.spelling {
            for (range,_) in super::extra::misspellings(&f.doc,custom){
                if f.cursor!=range.end && !range.contains(&f.cursor){flagged[range].fill(true);}
            }
        }
        self.parts.clear();
        self.pictures.clear();
        let mut cached = std::mem::take(&mut self.cached);
        self.width = size.width;
        let mut y = 16.;
        let mut index = 0;
        let mut number = Numbering::default();
        let mut hidden = 0;
        for (row, b) in f.doc.rows() {
            let grid = b.kind == 9;
            let head = (1..=3).contains(&b.kind);
            let numbered = number.prefix(b);
            if hidden > 0 && (!head || b.kind > hidden) {
                index += row.len() + 1;
                continue;
            }
            hidden = 0;
            let folded = head && editor.folds.contains(&index);
            if folded {
                hidden = b.kind
            }
            let prefix = match b.kind {
                4 => "•  ".into(),
                5 => numbered,
                _ if folded => "▸  ".into(),
                6 => "[ ]  ".into(),
                7 => "[x]  ".into(),
                _ => String::new(),
            };
            let indent = (f32::from(b.indent) * 18. * z).min(size.width * 0.45);
            let available = (size.width - 44. - indent).max(32.);
            if !b.image.is_empty() {
                let path = store::imgpath(editor.dir, &b.image);
                if !self.cached.contains_key(&path) {
                    // Iced was built without image codecs. Decode with our own bounded reader.
                    let decoded = cached.remove(&path).or_else(|| {
                        let data = crate::data::bounded(&path, 25 << 20).ok()?;
                        let mut reader = ::image::ImageReader::new(std::io::Cursor::new(data))
                            .with_guessed_format()
                            .ok()?;
                        let mut lim = ::image::Limits::default();
                        lim.max_image_width = Some(8192);
                        lim.max_image_height = Some(8192);
                        lim.max_alloc = Some(128 << 20);
                        reader.limits(lim);
                        let mut picture = reader.decode().ok()?;
                        if picture.width() > 2048 || picture.height() > 2048 {
                            picture = picture.thumbnail(2048, 2048)
                        }
                        let img = picture.into_rgba8();
                        let (iw, ih) = img.dimensions();
                        Some((iw, ih, image::Handle::from_rgba(iw, ih, img.into_raw())))
                    });
                    if let Some(pic) = decoded {
                        self.cached.insert(path.clone(), pic);
                    }
                }
                if let Some((iw, ih, handle)) = self.cached.get(&path).cloned() {
                    let scale = if b.image_width == 0 {
                        (available / iw as f32).min(300. * z / ih as f32).min(z)
                    } else {
                        (available * b.image_width as f32 / 100. / iw as f32)
                            .min(700. * z / ih as f32)
                    };
                    let offset = (available - iw as f32 * scale) * b.image_align as f32 / 2.;
                    let h = ih as f32 * scale;
                    self.pictures
                        .push((handle, line(20. + indent + offset, y, iw as f32 * scale, h)));
                    y += h + 10.
                }
            }
            let cells: Vec<_> = if grid {
                row.split(|c| c.s == "\t").collect()
            } else {
                vec![row]
            };
            let w = available / cells.len() as f32;
            let row_start = self.parts.len();
            let mut max_h = 0f32;
            for (col, cell) in cells.iter().enumerate() {
                let mut x = 20. + indent + col as f32 * w;
                let mul = z * match b.kind {
                    1 => 1.76,
                    2 => 1.46,
                    3 => 1.22,
                    _ => 1.,
                };
                let default = 17. * mul;
                let mut spans: Vec<text::Span<'_, ()>> = vec![];
                let mut attrs = vec![];
                if !prefix.is_empty() {
                    spans.push(text::Span::new(prefix.clone()).color(marker));
                    attrs.push((None, false, false, false, marker,false))
                }
                let mut bytes = vec![prefix.len()];
                for a in *cell {
                    bytes.push(*bytes.last().unwrap() + a.s.len())
                }
                let mut i = 0;
                let mut caret = None;
                while i < cell.len() {
                    let s = &cell[i].style;
                    let selected = selection.contains(&(index + i));
                    let mut j = i + 1;
                    while j < cell.len()
                        && cell[j].style == *s
                        && selection.contains(&(index + j)) == selected
                        && flagged[index+j]==flagged[index+i]
                        && hits[index + j] == hits[index + i]
                        && index + j != f.cursor
                    {
                        j += 1
                    }
                    let color = if !s.link.is_empty() {
                        rgb(HEX[3])
                    } else if head && s.color == 0 {
                        GOLD
                    } else {
                        rgb(HEX[s.color as usize])
                    };
                    let color = if editor.light && !selected && !hits[index + i] && s.highlight == 0
                    {
                        if !s.link.is_empty() {
                            rgb(0x005c99)
                        } else if head && s.color == 0 {
                            rgb(0x154d86)
                        } else {
                            rgb([
                                0x102942, 0x805300, 0x166239, 0x105791, 0xa12135, 0x66339a,
                                0x00645e, 0x9c4100, 0x425e75, 0x354250,
                            ][s.color as usize])
                        }
                    } else {
                        color
                    };
                    spans.push(
                        text::Span::new(string(&cell[i..j]))
                            .font(font(s, head))
                            .size(f32::from(s.size) * mul)
                            .color(color),
                    );
                    attrs.push((
                        if selected {
                            Some(rgb(0x405a69))
                        } else if hits[index + i] {
                            Some(rgb(0x875315))
                        } else if s.highlight > 0 {
                            Some(rgb(MARK_HEX[s.highlight as usize]))
                        } else {
                            None
                        },
                        s.underline || !s.link.is_empty(),
                        s.strike,
                        index + i == f.cursor,
                        color,flagged[index+i],
                    ));
                    i = j
                }
                if cell.is_empty() {
                    spans.push(text::Span::new(" "));
                    attrs.push((None, false, false, index == f.cursor, INK,false))
                }
                let p = P::with_spans(text::Text {
                    content: &spans,
                    bounds: Size::new((w - 12.).max(1.), f32::INFINITY),
                    size: default.into(),
                    line_height: text::LineHeight::Relative(1.35),
                    font: crate::typography::BODY,
                    horizontal_alignment: alignment::Horizontal::Left,
                    vertical_alignment: alignment::Vertical::Top,
                    shaping: text::Shaping::Advanced,
                    wrapping: text::Wrapping::WordOrGlyph,
                });
                let h = p.min_height().max(default * 1.35);
                let space = (w - p.min_width() - 10.).max(0.);
                x += match b.align {
                    1 => space / 2.,
                    2 => space,
                    _ => 0.,
                };
                let mut marks = vec![];
                let mut print_breaks = Vec::new();
                for (n, (sel, under, strike, cur, color, error)) in attrs.iter().enumerate() {
                    let rects = p.span_bounds(n);
                    for r in &rects {
                        let r = *r + Vector::new(x, y);
                        if h > 960. && print_breaks.last() != Some(&r.y) {
                            print_breaks.push(r.y);
                        }
                        if let Some(bg) = sel {
                            marks.push((r, *bg))
                        }
                        if *error {
                            let ink=if editor.light {rgb(0xac1230)}else{rgb(0xff9388)};
                            marks.push((line(r.x,r.y+r.height*0.98,r.width,1.6),ink));
                        }
                        if *under {
                            marks.push((line(r.x, r.y + r.height * 0.9, r.width, 1.), *color))
                        }
                        if *strike {
                            marks.push((line(r.x, r.y + r.height * 0.52, r.width, 1.4), *color))
                        }
                    }
                    if *cur {
                        if let Some(r) = rects.first() {
                            caret = Some(line(x + r.x, y + r.y, 1.6, r.height))
                        }
                    }
                    if f.cursor == index + cell.len() && !cell.is_empty() && n + 1 == attrs.len() {
                        if let Some(r) = rects.last() {
                            caret = Some(line(x + r.x + r.width, y + r.y, 1.6, r.height))
                        }
                    }
                }
                if let Some(c) = caret {
                    self.caret = c
                }
                if b.kind == 8 {
                    marks.push((line(x, y + h / 2., w - 8., 1.5), GOLD))
                }
                let prefix_width = if prefix.is_empty() {
                    0.
                } else {
                    p.span_bounds(0).first().map_or(0., |r| r.width)
                };
                self.parts.push(Part {
                    p,
                    x,
                    y,
                    w,
                    h,
                    first: index,
                    last: index + cell.len(),
                    bytes,
                    prefix: prefix_width,
                    check: matches!(b.kind, 6 | 7),
                    grid,
                    marks,
                    print_breaks,
                });
                index += cell.len() + 1;
                max_h = max_h.max(h)
            }
            if grid {
                for part in &mut self.parts[row_start..] {
                    part.h = max_h
                }
            }
            y += max_h + 7. + f32::from(b.gap) * 5. * z;
        }
        self.height = y + 20.;
        if self.rev != Some(editor.revision) {
            self.rev = Some(editor.revision);
            if self.caret.y < self.scroll + 4. {
                self.scroll = self.caret.y - 12.
            }
            if self.caret.y + self.caret.height > self.scroll + size.height - 6. {
                self.scroll = self.caret.y + self.caret.height + 15. - size.height
            }
        }
        self.scroll = self.scroll.clamp(0., (self.height - size.height).max(0.))
    }
    fn hit(&self, x: f32, y: f32) -> (usize, bool) {
        let mut best = f32::MAX;
        let mut result = (0, false);
        for p in &self.parts {
            let dy = (p.y - y).max(0.) + (y - p.y - p.h).max(0.);
            let dx = (p.x - x).max(0.) + (x - p.x - p.w).max(0.);
            let dist = dy * 10000. + dx;
            if dist >= best {
                continue;
            }
            best = dist;
            let at =
                p.p.hit_test(Point::new((x - p.x).max(0.), (y - p.y).clamp(0., p.h - 1.)))
                    .map_or(0, |h| h.cursor());
            let pos = p.bytes.partition_point(|b| *b <= at).saturating_sub(1);
            result = (
                (p.first + pos).min(p.last),
                p.check && dy == 0. && x >= p.x && x - p.x < p.prefix,
            )
        }
        result
    }
}
impl iced::advanced::widget::operation::Focusable for State {
    fn is_focused(&self)->bool{self.focus}
    fn focus(&mut self){self.focus=true}
    fn unfocus(&mut self){self.focus=false}
}
impl Widget<Msg, Theme, Renderer> for Paper<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }
    fn operate(&self,tree:&mut Tree,_:Layout<'_>,_:&Renderer,op:&mut dyn iced::advanced::widget::Operation){
        if !self.preview{op.focusable(tree.state.downcast_mut::<State>(),None)}
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }
    fn layout(&self, tree: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        let size = limits.max();
        let state = tree.state.downcast_mut::<State>();
        state.build(self, size);
        layout::Node::new(size)
    }
    fn draw(
        &self,
        tree: &Tree,
        r: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        l: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let st = tree.state.downcast_ref::<State>();
        let b = l.bounds();
        let delta = Vector::new(b.x, b.y - st.scroll);
        r.with_layer(b, |r| {
            let colors = crate::appearance::palette(theme);
            quad(
                r,
                b,
                if colors.light() {
                    colors.panel
                } else {
                    colors.rail
                },
            );
            for (img, rect) in &st.pictures {
                r.draw_image(image::Image::new(img.clone()), *rect + delta)
            }
            for p in &st.parts {
                if p.y + p.h < st.scroll || p.y > st.scroll + b.height {
                    continue;
                }
                if p.grid {
                    quad(
                        r,
                        line(p.x - 4., p.y - 3., p.w - 2., p.h + 6.) + delta,
                        colors.panel,
                    )
                }
                for (rect, col) in &p.marks {
                    quad(r, *rect + delta, *col)
                }
                r.fill_paragraph(&p.p, Point::new(p.x, p.y) + delta, INK, b);
            }
            if !self.preview && st.focus {
                quad(r, st.caret + delta, colors.gold)
            }
            if st.height > b.height {
                quad(
                    r,
                    line(
                        b.x + b.width - 6.,
                        b.y + st.scroll * b.height / st.height,
                        4.,
                        b.height * b.height / st.height,
                    ),
                    SAGE,
                )
            }
        })
    }
    fn mouse_interaction(
        &self,
        _: &Tree,
        l: Layout<'_>,
        c: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if c.is_over(l.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::default()
        }
    }
    fn on_event(
        &mut self,
        tree: &mut Tree,
        ev: Event,
        l: Layout<'_>,
        c: mouse::Cursor,
        _: &Renderer,
        clip: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        _: &Rectangle,
    ) -> event::Status {
        let st = tree.state.downcast_mut::<State>();
        let b = l.bounds();
        let f = self.frame;
        let ignored = event::Status::Ignored;
        let captured = event::Status::Captured;
        use mouse::Event as ME;
        use Msg::*;
        let m = match ev {
            Event::Mouse(ME::WheelScrolled { delta }) if c.is_over(b) => {
                let n = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y * 42.,
                    mouse::ScrollDelta::Pixels { y, .. } => y,
                };
                st.scroll = (st.scroll - n).clamp(0., (st.height - b.height).max(0.));
                shell.request_redraw(iced::window::RedrawRequest::NextFrame);
                return captured;
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => {
                st.shift = m.shift();
                st.command = m.command();
                return ignored;
            }
            Event::Mouse(ME::ButtonPressed(mouse::Button::Right)) if !self.preview => {
                let Some(p)=c.position_in(b) else{return ignored};
                let (i,_)=st.hit(p.x,p.y+st.scroll);
                st.focus=true;
                st.drag=false;
                Context(i)
            }
            Event::Mouse(ME::ButtonPressed(mouse::Button::Left)) => {
                st.preferred_x = None;
                st.drag_span = None;
                st.focus = c.is_over(b);
                let Some(p) = c.position_in(b) else {
                    return ignored;
                };
                let (i, check) = st.hit(p.x, p.y + st.scroll);
                if st.command && !self.preview {
                    if let Some(key) = f
                        .doc
                        .0
                        .get(i)
                        .and_then(|a| a.style.link.strip_prefix("ecc:"))
                    {
                        shell.publish(Extra(super::extra::Action::Follow(key.to_string())));
                        return captured;
                    }
                }
                st.drag = !check;
                if check && !self.preview {
                    Check(i)
                } else {
                    let click = mouse::Click::new(p, mouse::Button::Left, st.click);
                    st.click = Some(click);
                    use mouse::click::Kind;
                    match click.kind() {
                        Kind::Single => Go(i, st.shift),
                        kind => {
                            let para = matches!(kind, Kind::Triple);
                            let r = if para {
                                f.doc.start(i)..f.doc.end(i)
                            } else {
                                f.doc.word_at(i)
                            };
                            st.drag_span = Some((r.start, r.end, para));
                            Span(r.start, r.end)
                        }
                    }
                }
            }
            Event::Mouse(ME::ButtonReleased(_)) => {
                st.drag = false;
                return ignored;
            }
            Event::Mouse(ME::CursorMoved { position }) if st.drag => {
                let i = st.hit(position.x - b.x, position.y - b.y + st.scroll).0;
                if let Some((start, end, para)) = st.drag_span {
                    let r = if para {
                        f.doc.start(i)..f.doc.end(i)
                    } else {
                        f.doc.word_at(i)
                    };
                    if i < start {
                        Span(end, r.start)
                    } else {
                        Span(start, r.end.max(end))
                    }
                } else {
                    Go(i, true)
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                text,
                ..
            }) if st.focus => {
                st.click = None;
                if !matches!(
                    key.as_ref(),
                    Key::Named(Named::ArrowUp | Named::ArrowDown | Named::PageDown | Named::PageUp)
                ) {
                    st.preferred_x = None
                }
                let shift = modifiers.shift();
                if shift && key.as_ref()==Key::Named(Named::F10) && !self.preview {
                    shell.publish(Context(f.range().start));
                    return captured;
                }
                let jump = modifiers.command();
                let i = f.cursor;
                if let Key::Character(k) = key.as_ref() {
                    if crate::ui::find::shortcut(k,modifiers){return iced::event::Status::Ignored}
                    if jump {
                        if !shift {
                            if let Some(a) = super::extra::command(self.keys, &k.to_lowercase()) {
                                if matches!(a, Tools(_)) {
                                    st.focus = false
                                }
                                shell.publish(a);
                                return captured;
                            }
                        }
                        let action = match k.to_lowercase().as_str() {
                            "a" => All,
                            "c" | "x" => {
                                if f.range().is_empty() {
                                    return captured;
                                }
                                clip.write(clipboard::Kind::Standard, f.selected());
                                if k.eq_ignore_ascii_case("c")
                                    || self.preview
                                    || f.range().is_empty()
                                {
                                    return captured;
                                }
                                Insert(String::new())
                            }
                            "v" => {
                                if let Some(s) = clip.read(clipboard::Kind::Standard) {
                                    Paste(s)
                                } else {
                                    return captured;
                                }
                            }
                            "b" if shift => ClearStyle,
                            "+" | "=" => Zoom(5),
                            "-" => Zoom(-5),
                            "z" if shift => Redo,
                            _ => return ignored,
                        };
                        shell.publish(action);
                        return captured;
                    }
                }
                match key.as_ref() {
                    Key::Named(Named::ArrowLeft) => Go(
                        if !shift && !f.range().is_empty() {
                            f.range().start
                        } else {
                            if jump {
                                f.doc.jump(i, true)
                            } else {
                                i.saturating_sub(1)
                            }
                        },
                        shift,
                    ),
                    Key::Named(Named::ArrowRight) => Go(
                        if !shift && !f.range().is_empty() {
                            f.range().end
                        } else {
                            if jump {
                                f.doc.jump(i, false)
                            } else {
                                i + 1
                            }
                        },
                        shift,
                    ),
                    Key::Named(Named::Home) => Go(if jump { 0 } else { f.doc.start(i) }, shift),
                    Key::Named(Named::End) => {
                        Go(if jump { f.doc.len() } else { f.doc.end(i) }, shift)
                    }
                    Key::Named(Named::PageUp | Named::PageDown) => {
                        let direction = if key == Key::Named(Named::PageUp) {
                            -1.
                        } else {
                            1.
                        };
                        let x = *st.preferred_x.get_or_insert(st.caret.x);
                        Go(
                            st.hit(
                                x,
                                st.caret.y + direction * (b.height - st.caret.height).max(1.),
                            )
                            .0,
                            shift,
                        )
                    }
                    Key::Named(Named::ArrowUp | Named::ArrowDown) => {
                        let up = key == Key::Named(Named::ArrowUp);
                        let y = if up {
                            st.caret.y - 9.
                        } else {
                            st.caret.y + st.caret.height + 9.
                        };
                        let x = *st.preferred_x.get_or_insert(st.caret.x);
                        Go(st.hit(x, y).0, shift)
                    }
                    Key::Named(Named::Enter) if jump && f.doc.block(i).kind == 9 => {
                        Grid(crate::notes::model::Grid::Row)
                    }
                    Key::Named(Named::Enter) => Insert("\n".into()),
                    Key::Named(Named::Tab) if shift || jump => return ignored,
                    Key::Named(Named::Tab) => Insert("\t".into()),
                    Key::Named(Named::Backspace) if jump => DeleteWord(true),
                    Key::Named(Named::Delete) if jump => DeleteWord(false),
                    Key::Named(Named::Backspace) => Erase(true),
                    Key::Named(Named::Delete) => Erase(false),
                    _ => {
                        if let Some(s) = text.filter(|x| {
                            !jump && !modifiers.alt() && !x.chars().any(char::is_control)
                        }) {
                            Insert(s.to_string())
                        } else {
                            return ignored;
                        }
                    }
                }
            }
            _ => return ignored,
        };
        shell.publish(m);
        captured
    }
}

// Use the same layout engine for the light paper preview, PDF and system print.
pub(super) struct PrintLine {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub text: String,
}
pub(super) fn pages(
    doc: Doc,
    dir: &std::path::Path,
    mut consume: impl FnMut(tiny_skia::Pixmap, Vec<PrintLine>) -> Result<(), String>,
) -> Result<(), String> {
    let frame = Frame::new(doc);
    if frame.doc.len() > 100_000 || frame.doc.rows().count() > 5000 {
        return Err(
            "Print shorter sections of this note (100,000 characters or 5,000 lines per job)."
                .into(),
        );
    }
    let paper = Paper {
        spelling:None,
        frame: &frame,
        dir,
        folds: &Default::default(),
        keys: &Default::default(),
        find: "",
        light: true,
        preview: true,
        revision: 0,
        refocus: 0,
        zoom: 1.,
    };
    let mut st = State::default();
    let size = Size::new(816., 1056.);
    let body = Size::new(740., 960.);
    let mut images = std::collections::HashSet::new();
    let mut pixels = 0u64;
    for (_, b) in frame.doc.rows() {
        if !b.image.is_empty() && images.insert(&b.image) {
            let path = store::imgpath(dir, &b.image);
            let bytes = crate::data::bounded(&path, 25 << 20)
                .map_err(|e| format!("Inline picture unavailable. {e}"))?;
            let (w, h) = ::image::ImageReader::new(std::io::Cursor::new(bytes))
                .with_guessed_format()
                .map_err(|e| e.to_string())?
                .into_dimensions()
                .map_err(|e| e.to_string())?;
            pixels += w.min(2048) as u64 * h.min(2048) as u64;
            if pixels > 24_000_000 {
                return Err("Too many pictures for one print job.".into());
            }
        }
    }
    st.build(&paper, body);
    if st.cached.len() != images.len() {
        return Err("An inline picture could not be printed.".into());
    }
    let mut page_top = 0.;
    let mut pages = 0;
    let viewport = iced_graphics::Viewport::with_physical_size(Size::new(1632, 2112), 2.);
    while page_top < st.height - 20. {
        pages += 1;
        if pages > 100 {
            return Err("Print limit is 100 pages per job.".into());
        }
        let mut bottom = page_top + body.height;
        for (y, h) in st
            .parts
            .iter()
            .map(|p| (p.y, p.h))
            .chain(st.pictures.iter().map(|(_, r)| (r.y, r.height)))
        {
            if y > page_top + 1. && y < bottom && y + h > bottom {
                bottom = y - 0.5
            }
        }
        // Split a long paragraph at a line boundary.
        for p in &st.parts {
            if p.y <= page_top + 1. && p.y + p.h > bottom {
                if let Some(y) = p
                    .print_breaks
                    .iter()
                    .copied()
                    .filter(|y| *y > page_top + 1. && *y <= bottom)
                    .max_by(f32::total_cmp)
                {
                    bottom = y;
                }
            }
        }
        let clip = line(38., 48., body.width, bottom - page_top);
        let delta = Vector::new(38., 48. - page_top);
        let mut r = Renderer::Secondary(iced_tiny_skia::Renderer::new(
            crate::typography::BODY,
            iced::Pixels(16.),
        ));
        r.with_layer(clip, |r| {
            for (img, rect) in &st.pictures {
                if rect.y + rect.height > page_top && rect.y < bottom {
                    r.draw_image(image::Image::new(img.clone()), *rect + delta)
                }
            }
            for p in &st.parts {
                if p.y + p.h <= page_top || p.y >= bottom {
                    continue;
                }
                if p.grid {
                    quad(
                        r,
                        line(p.x - 3., p.y - 2., p.w - 2., p.h + 4.) + delta,
                        rgb(0xeaf1f6),
                    )
                }
                for (rect, col) in &p.marks {
                    quad(r, *rect + delta, *col)
                }
                r.fill_paragraph(&p.p, Point::new(p.x, p.y) + delta, Color::BLACK, clip);
            }
        });
        let mut pm = tiny_skia::Pixmap::new(1632, 2112).ok_or("Page allocation failed")?;
        if let Renderer::Secondary(r) = &mut r {
            r.draw::<String>(
                &mut pm.as_mut(),
                &mut tiny_skia::Mask::new(1632, 2112).ok_or("Page mask failed")?,
                &viewport,
                &[Rectangle::with_size(size)],
                Color::WHITE,
                &[],
            );
        }
        let mut lines = Vec::new();
        for part in &st.parts {
            if part.y + part.h <= page_top || part.y >= bottom {
                continue;
            }
            for run in part.p.buffer().layout_runs() {
                let y = part.y + run.line_y;
                if y < page_top || y >= bottom {
                    continue;
                }
                let Some(start) = run.glyphs.iter().map(|g| g.start).min() else {
                    continue;
                };
                let end = run.glyphs.iter().map(|g| g.end).max().unwrap();
                if let Some(s) = run.text.get(start..end) {
                    lines.push(PrintLine {
                        x: part.x + delta.x,
                        y: y + delta.y,
                        width: run.line_w,
                        height: run.line_height,
                        text: s.into(),
                    });
                }
            }
        }
        consume(pm, lines)?;
        page_top = bottom;
    }
    Ok(())
}
