use super::*;
use iced::{Pixels, Rectangle, Renderer};
fn fresh() -> Editor {
    Editor::open(crate::test_support::temp_dir("eso8"))
}
fn send(e: &mut Editor, m: Msg) {
    let _ = e.update(m);
}
#[test]
fn graphemes() {
    let mut f = Frame::new(Doc::plain("e\u{301}雪👩‍💻"));
    assert_eq!(f.doc.len(), 3);
    f.go(1, false);
    f.go(3, true);
    f.format(Format::Bold);
    f.format(Format::Italic);
    assert!(f.doc.0[1].style.bold);
    assert!(!f.doc.0[0].style.bold);
    f.insert("🎯");
    assert_eq!(f.doc.text(), "e\u{301}🎯");
    assert!(f.doc.0[1].style.italic);
    f.insert("o");
    f.insert("\u{301}");
    assert_eq!(f.doc.len(), 3)
}
#[test]
fn history_and_find() {
    let mut a = fresh();
    send(&mut a, New);
    send(&mut a, Insert("ice ice ice".into()));
    a.find = "ice".into();
    a.replace = "frost".into();
    send(&mut a, Replace(true));
    assert_eq!(a.f.doc.text(), "frost frost frost");
    send(&mut a, Undo);
    assert_eq!(a.f.doc.text(), "ice ice ice");
    send(&mut a, Redo);
    assert_eq!(a.f.doc.text(), "frost frost frost");
    send(&mut a, All);
    send(&mut a, Fmt(Format::Underline));
    send(&mut a, Undo);
    assert!(!a.f.doc.0[0].style.underline);
    send(&mut a, Redo);
    assert!(a.f.doc.0[0].style.underline)
}
#[test]
fn autosave_recovery() {
    let mut a = fresh();
    let d = a.dir.clone();
    send(&mut a, New);
    send(&mut a, Insert("Saved 1".into()));
    a.when = Instant::now() - Duration::from_secs(5);
    send(&mut a, Tick);
    assert!(!a.dirty);
    send(&mut a, Insert("!".into()));
    send(&mut a, Save);
    assert!(Editor::open(d.clone()).locked);
    drop(a);
    let a = Editor::open(d.clone());
    assert_eq!(a.f.doc.text(), "Saved 1!");
    drop(a);
    fs::write(d.join("notes.json"), "broken").unwrap();
    let mut a = Editor::open(d.clone());
    assert!(a.locked);
    assert!(!a.save());
    send(&mut a, Ask(2));
    send(&mut a, Confirm);
    assert!(!a.locked);
    assert_eq!(a.f.doc.text(), "Saved 1");
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn tables_and_images() {
    let mut a = fresh();
    send(&mut a, New);
    send(&mut a, Table);
    assert_eq!(a.f.doc.rows().filter(|(_, x)| x.kind == 9).count(), 2);
    a.find = "Item".into();
    send(&mut a, Find);
    send(&mut a, Insert("Bow".into()));
    assert!(a.f.doc.text().contains("Bow\tValue"));
    let p = a.dir.join("picture.png");
    image::RgbaImage::new(40, 30).save(&p).unwrap();
    a.file(1, p.clone()).unwrap();
    let id = a.f.doc.block(a.f.cursor).image.clone();
    fs::remove_file(p).unwrap();
    assert!(store::imgpath(&a.dir, &id).is_file());
    assert!(a.save());
    let b = store::load(&a.dir.join("notes.json")).unwrap();
    assert_eq!(b.notes[1].doc, a.f.doc)
}
#[test]
fn formats_and_lists() {
    let mut f = Frame::new(formats::markdown(
        "# Frost\n\n- [ ] Check gear\n- [x] **Ready**",
    ));
    assert_eq!(
        f.doc.rows().map(|(_, x)| x.kind).collect::<Vec<_>>(),
        vec![1, 6, 7]
    );
    assert!(f.doc.0.iter().any(|a| a.style.bold));
    f.go(3, true);
    f.format(Format::Color(3));
    f.format(Format::Size(5));
    let out = formats::export(&f.doc, "html");
    let r = formats::html(&out);
    assert_eq!(r.text(), f.doc.text());
    assert_eq!(r.0[0].style, f.doc.0[0].style);
    assert_eq!(formats::export(&r, "txt"), f.doc.text());
    assert!(formats::export(&f.doc, "md").contains("**Ready**"));
    assert_eq!(
        formats::html("<p>Hi <b>there</b></p><script>ignore</script>").text(),
        "Hi there"
    )
}
#[test]
fn draft_and_delete() {
    let mut a = fresh();
    send(&mut a, Duplicate);
    send(&mut a, Source);
    send(&mut a, All);
    send(&mut a, Insert("## Test".into()));
    send(&mut a, Preview);
    assert_eq!(a.preview.as_ref().unwrap().doc.block(0).kind, 2);
    assert!(a.save());
    let d = a.dir.clone();
    drop(a);
    let mut a = Editor::open(d);
    assert!(a.source);
    send(&mut a, Apply);
    send(&mut a, Confirm);
    assert_eq!(a.f.doc.text(), "Test");
    send(&mut a, Ask(1));
    send(&mut a, Ask(0));
    assert_eq!(a.book.notes.len(), 2);
    send(&mut a, Ask(1));
    send(&mut a, Confirm);
    assert_eq!(a.book.notes.len(), 1)
}
#[test]
fn render_editor() {
    let mut app = fresh();
    let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
        crate::typography::test_font(),
        Pixels(16.),
    ));
    for (w, h) in [(1360, 870), (1000, 690)] {
        let size = Size::new(w as f32, h as f32);
        let vp = iced_graphics::Viewport::with_physical_size(Size::new(w, h), 1.);
        for screen in 0..3 {
            app.activate();
            if screen == 1 {
                send(&mut app, Go(6, true));
                send(&mut app, Fmt(Format::Italic));
                send(&mut app, Tools(1));
            }
            if screen == 2 {
                send(&mut app, Zoom(20));
                send(&mut app, All);
                send(&mut app, Insert("The frost staff · ".repeat(45)))
            }
            let mut ui = iced_runtime::UserInterface::build(
                app.view(),
                size,
                Default::default(),
                &mut renderer,
            );
            ui.draw(
                &mut renderer,
                &theme(),
                &iced_core::renderer::Style { text_color: INK },
                iced_core::mouse::Cursor::Unavailable,
            );
            if let Renderer::Secondary(r) = &mut renderer {
                let mut pm = tiny_skia::Pixmap::new(w, h).unwrap();
                r.draw::<String>(
                    &mut pm.as_mut(),
                    &mut tiny_skia::Mask::new(w, h).unwrap(),
                    &vp,
                    &[Rectangle::with_size(size)],
                    iced::color!(0x121510),
                    &[],
                );
                assert!(pm.data().chunks_exact(4).any(|p| p[0] > 150));
                if std::env::var_os("ESO_PREVIEW_PNG").is_some() {
                    for pixel in pm.data_mut().chunks_exact_mut(4) {
                        pixel.swap(0, 2)
                    }
                    pm.save_png(format!("editor-{w}-{screen}.png")).unwrap()
                }
            }
            if screen == 0 {
                use iced_core::{
                    keyboard::{
                        self,
                        key::{Code, Physical},
                        Key, Modifiers,
                    },
                    mouse, Event, Point,
                };
                let mut messages = vec![];
                struct Clip(String);
                impl iced_core::Clipboard for Clip {
                    fn read(&self, _: iced_core::clipboard::Kind) -> Option<String> {
                        Some(self.0.clone())
                    }
                    fn write(&mut self, _: iced_core::clipboard::Kind, x: String) {
                        self.0 = x
                    }
                }
                let mut clip = Clip("Pasted text".into());
                let pos = mouse::Cursor::Available(Point::new(310., 310.));
                let key = |ch: &'static str, m| {
                    Event::Keyboard(keyboard::Event::KeyPressed {
                        key: Key::Character(ch.into()),
                        modified_key: Key::Character(ch.into()),
                        physical_key: Physical::Code(Code::KeyB),
                        location: keyboard::Location::Standard,
                        modifiers: m,
                        text: Some(ch.into()),
                    })
                };
                let _ = ui.update(
                    &[
                        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                        key("b", Modifiers::COMMAND),
                        key("雪", Modifiers::empty()),
                        key("v", Modifiers::COMMAND),
                        Event::Mouse(mouse::Event::WheelScrolled {
                            delta: mouse::ScrollDelta::Lines { x: 0., y: -3. },
                        }),
                    ],
                    pos,
                    &mut renderer,
                    &mut clip,
                    &mut messages,
                );
                assert!(
                    messages.iter().any(|m| matches!(m, Fmt(Format::Bold))),
                    "{messages:?}"
                );
                assert!(messages.iter().any(|m| matches!(m,Insert(x)if x=="雪")));
                assert!(messages
                    .iter()
                    .any(|m| matches!(m,Paste(x)if x=="Pasted text")));
            }
        }
    }
}
#[test]
fn portable_files() {
    let mut e = fresh();
    let dir = e.dir.join("test-export");
    fs::create_dir_all(&dir).unwrap();
    let png = dir.join("test.png");
    image::RgbaImage::new(24, 15).save(&png).unwrap();
    send(&mut e, New);
    send(&mut e, Insert("Frost build".into()));
    e.file(1, png).unwrap();
    let other = crate::test_support::temp_dir("exports");
    fs::create_dir_all(&other).unwrap();
    for (k, ext) in [(2, "txt"), (3, "md"), (4, "html")] {
        let p = other.join(format!("Frost.{ext}"));
        e.file(k, p.clone()).unwrap();
        let mut reader = fresh();
        reader.file(0, p).unwrap();
        assert!(reader.f.doc.text().contains("Frost build"));
        if k != 2 {
            let id = &reader.f.doc.block(0).image;
            assert!(!id.is_empty(), "{ext}");
            assert!(store::imgpath(&reader.dir, id).is_file());
            assert_ne!(id, &e.f.doc.block(0).image)
        }
    }
    let p = other.join("sandbox-note.txt");
    fs::write(&p, "Old title\nBody of lab").unwrap();
    e.file(0, p).unwrap();
    assert_eq!(e.note().title, "Old title");
    assert_eq!(e.f.doc.text(), "Body of lab");
}
#[test]
fn replace_all_does_not_repeat_new_content() {
    let mut e = fresh();
    send(&mut e, New);
    send(&mut e, Insert("xx".into()));
    e.find = "x".into();
    e.replace = "xx".into();
    send(&mut e, Replace(true));
    assert_eq!(e.f.doc.text(), "xxxx")
}

#[test]
fn grouped_history_boundaries() {
    let mut e = fresh();
    send(&mut e, New);
    for x in "Frost".chars() {
        send(&mut e, Insert(x.to_string()))
    }
    send(&mut e, Undo);
    assert_eq!(e.f.doc.text(), "");
    send(&mut e, Redo);
    assert_eq!(e.f.doc.text(), "Frost");
    send(&mut e, Paste(" staff".into()));
    send(&mut e, Undo);
    assert_eq!(e.f.doc.text(), "Frost");
    send(&mut e, Erase(true));
    send(&mut e, Erase(true));
    assert_eq!(e.f.doc.text(), "Fro");
    send(&mut e, Undo);
    assert_eq!(e.f.doc.text(), "Frost");
    send(&mut e, Go(0, false));
    send(&mut e, Insert("A".into()));
    send(&mut e, Go(1, false));
    send(&mut e, Insert("B".into()));
    send(&mut e, Undo);
    assert_eq!(e.f.doc.text(), "AFrost");
}
#[test]
fn selection_across_paragraphs() {
    let mut e = fresh();
    send(&mut e, New);
    send(&mut e, Paste("Ice staff\nHealer".into()));
    send(&mut e, Span(13, 4));
    assert_eq!(e.f.selected(), "staff\nHea");
    send(&mut e, Fmt(Format::Bold));
    send(&mut e, Fmt(Format::Kind(2)));
    send(&mut e, ClearStyle);
    assert!(!e.f.doc.0[5].style.bold);
    assert_eq!(e.f.doc.block(11).kind, 2);
    send(&mut e, Undo);
    assert!(e.f.doc.0[11].style.bold);
    send(&mut e, DeleteWord(false));
    assert_eq!(e.f.doc.text(), "Ice ler");
    send(&mut e, Undo);
    assert_eq!(e.f.selected(), "staff\nHea");
}
#[test]
fn word_motion_unicode() {
    let mut e = fresh();
    send(&mut e, New);
    send(&mut e, Paste("Cafe\u{301},   frost\n👩‍💻 gear".into()));
    let d = &e.f.doc;
    assert_eq!(string(&d.0[d.word_at(2)]), "Cafe\u{301}");
    assert_eq!(d.jump(0, false), 8);
    assert_eq!(d.jump(8, true), 0);
    assert_eq!(string(&d.0[d.word_at(14)]), "👩‍💻");
    send(&mut e, Go(8, false));
    send(&mut e, DeleteWord(true));
    assert_eq!(e.f.doc.text(), "frost\n👩‍💻 gear");
    send(&mut e, DeleteWord(false));
    assert_eq!(e.f.doc.text(), "👩‍💻 gear");
    send(&mut e, Undo);
    assert_eq!(e.f.cursor, 0);
}
#[test]
fn no_edits_in_preview() {
    let mut e = fresh();
    send(&mut e, Source);
    send(&mut e, Preview);
    let before = e.f.doc.clone();
    for m in [
        All,
        Span(0, 5),
        DeleteWord(false),
        ClearStyle,
        Paste("a".into()),
        Undo,
    ] {
        send(&mut e, m)
    }
    assert_eq!(e.f.doc, before);
    assert!(e.f.range().is_empty());
}

#[test]
fn mouse_word_paragraph_and_shift() {
    use iced_core::{
        keyboard::{Event as KE, Modifiers},
        mouse, Event, Point,
    };
    let a = fresh();
    let frame = Frame::new(Doc::plain("Frost staff\nSecond row"));
    let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
        crate::typography::test_font(),
        Pixels(16.),
    ));
    let sheet: Element<Msg> = Element::new(paper::Paper {
        spelling:None,
        folds: &a.extra.folds,
        keys: a.shortcuts(),
        light: false,
        find: "",
        frame: &frame,
        zoom: 1.,
        revision: 0,
        refocus: 0,
        dir: &a.dir,
        preview: false,
    });
    let mut ui = iced_runtime::UserInterface::build(
        sheet,
        Size::new(550., 230.),
        Default::default(),
        &mut renderer,
    );
    let mut messages = vec![];
    let mut clicks = vec![];
    for _ in 0..3 {
        clicks.push(Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        )));
        clicks.push(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        )));
    }
    let _ = ui.update(
        &clicks,
        mouse::Cursor::Available(Point::new(35., 25.)),
        &mut renderer,
        &mut iced_core::clipboard::Null,
        &mut messages,
    );
    assert!(
        matches!(messages.as_slice(), [Go(_, false), Span(0, 5), Span(0, 11)]),
        "{messages:?}"
    );
    messages.clear();
    let _ = ui.update(
        &[
            Event::Keyboard(KE::ModifiersChanged(Modifiers::SHIFT)),
            clicks[0].clone(),
        ],
        mouse::Cursor::Available(Point::new(240., 55.)),
        &mut renderer,
        &mut iced_core::clipboard::Null,
        &mut messages,
    );
    assert!(
        matches!(messages.as_slice(), [Go(22, true)]),
        "{messages:?}"
    );
}

fn workspace() -> (crate::App, PathBuf) {
    use serde_json::json;
    let mut app = crate::App::default();
    let dir = crate::test_support::temp_dir("notes-integrated");
    app.setup = None;
    app.store = crate::store::Store::open(dir.join("workspace-v1.json"), &mut app.reference);
    let mut v: serde_json::Value =
        serde_json::from_str(include_str!("../../assets/starter.json")).unwrap();
    v["notes"] = json!([{"id":"n1","title":"Warden · Frost build","category":"Builds","tags":["Gear","Frost"],"type":"Build Planner","pinned":true,"content":"# Frost staff\n\n**Trial plan**\n\n- [ ] Check frost resistance\n- [ ] Equip the frost staff\n\n## Companion\n\nSharp-as-Night · Tank","attachments":[{"id":"att1","name":"parse.log","caption":"First attempt"}],"extra":"preserve"},{"id":"other","title":"Crafting route","category":"Crafting","content":"Clothier\nWoodworking","archived":true}]);
    app.store.start(&mut app.reference, v).unwrap();
    let _ = app.update(crate::Msg::Page(12));
    assert!(app.editor.is_some());
    (app, dir)
}
fn act(a: &mut crate::App, m: Msg) {
    let _ = a.update(crate::Msg::Notes(m));
}
#[test]
fn switch_page_commits_and_recovers_notes_only() {
    let (mut a, d) = workspace();
    let before = a.reference.data.clone();
    act(&mut a, Span(0, 5));
    act(&mut a, Fmt(Format::Highlight(2)));
    act(&mut a, Field(0, "Updated".into()));
    let _ = a.update(crate::Msg::Page(0));
    assert!(a.editor.is_none());
    let v = &a.reference.data;
    let edited = &v["notes"][0];
    let old = &before["notes"][0];
    for k in ["id", "type", "attachments", "tags", "extra"] {
        assert_eq!(edited[k], old[k])
    }
    assert_eq!(edited["originalContent"], old["content"]);
    assert_eq!(v["notes"][1], before["notes"][1]);
    assert_eq!(v["items"], before["items"]);
    assert!(d.join("notes-v1/before-phase8c.json").exists());
    let mut r = crate::data::Reference {
        data: serde_json::Value::Null,
        origin: String::new(),
        warning: String::new(),
    };
    let _ = crate::store::Store::open(a.store.path.clone(), &mut r);
    assert_eq!(&r.data, v);
    let _ = a.update(crate::Msg::Page(12));
    assert_eq!(a.editor.as_ref().unwrap().f.doc.0[0].style.highlight, 2);
    act(&mut a, Ask(2));
    act(&mut a, Confirm);
    assert_eq!(a.reference.data["notes"], before["notes"]);
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn external_change_keeps_unsaved_editor_open() {
    let (mut a, d) = workspace();
    act(&mut a, Field(0, "Draft".into()));
    let mut changed = a.reference.data.clone();
    changed["external"] = true.into();
    fs::write(&a.store.path, serde_json::to_vec(&changed).unwrap()).unwrap();
    let _ = a.update(crate::Msg::Page(7));
    assert_eq!(a.page, 12);
    assert!(a.editor.as_ref().unwrap().dirty);
    assert_eq!(a.editor.as_ref().unwrap().note().title, "Draft");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&fs::read(&a.store.path).unwrap()).unwrap(),
        changed
    );
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn table_and_image_controls() {
    let mut a = fresh();
    send(&mut a, New);
    send(&mut a, Table);
    send(&mut a, Fmt(Format::Highlight(3)));
    send(&mut a, Grid(model::Grid::Column));
    assert!(a.f.doc.text().contains("Item\t\tValue"));
    send(&mut a, Grid(model::Grid::Row));
    assert_eq!(a.f.doc.rows().filter(|(_, b)| b.kind == 9).count(), 3);
    send(&mut a, Grid(model::Grid::RemoveRow));
    send(&mut a, Grid(model::Grid::RemoveColumn));
    assert!(a.f.doc.text().contains("Name\tAmount"));
    assert!(a.f.doc.0.iter().any(|x| x.style.highlight == 3));
    send(&mut a, Fmt(Format::Image("i123".into())));
    send(&mut a, Fmt(Format::ImageWidth(50)));
    send(&mut a, Fmt(Format::ImageAlign(2)));
    let again: Doc = serde_json::from_slice(&serde_json::to_vec(&a.f.doc).unwrap()).unwrap();
    assert_eq!(again.block(a.f.cursor).image_width, 50);
    assert_eq!(again.block(a.f.cursor).image_align, 2);
    send(&mut a, Undo);
    assert_eq!(a.f.doc.block(a.f.cursor).image_align, 0);
}
#[test]
fn integrated_archive_search_delete() {
    let (mut a, d) = workspace();
    act(&mut a, Tools(1));
    act(&mut a, Field(4, "frost".into()));
    act(&mut a, Previous);
    let e = a.editor.as_ref().unwrap();
    assert_eq!(e.f.selected(), "frost");
    assert_eq!(e.f.matches("frost").len(), 2);
    act(&mut a, Archive);
    act(&mut a, Save);
    assert_eq!(a.reference.data["notes"][0]["archived"], true);
    act(&mut a, Duplicate);
    act(&mut a, Save);
    assert_ne!(a.reference.data["notes"][2]["id"], "n1");
    assert_eq!(a.reference.data["notes"][2]["archived"], false);
    act(&mut a, Ask(1));
    act(&mut a, Confirm);
    assert_eq!(a.reference.rows("notes").len(), 2);
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn import_lab_without_changing_original() {
    let mut lab = fresh();
    let img = lab.dir.join("sample.png");
    image::RgbaImage::new(23, 34).save(&img).unwrap();
    lab.file(1, img).unwrap();
    assert!(lab.save());
    let p = lab.dir.join("notes.json");
    let original = fs::read(&p).unwrap();
    let (mut a, d) = workspace();
    act(&mut a, Path(0, Some(p.clone())));
    act(&mut a, Save);
    assert_eq!(a.reference.rows("notes").len(), 3);
    let e = a.editor.as_ref().unwrap();
    assert!(store::imgpath(&e.dir, &e.f.doc.block(0).image).is_file());
    assert_eq!(original, fs::read(p).unwrap());
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn integrated_screens() {
    let (mut app, d) = workspace();
    let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
        crate::typography::test_font(),
        Pixels(16.),
    ));
    for (i, (w, h)) in [
        (1440, 900),
        (900, 660),
        (1912, 1010),
        (1000, 690),
        (1300, 700),
        (910, 660),
        (1366, 768),
        (930, 675),
        (920, 660),
        (925, 680),
        (935, 675),
    ]
    .into_iter()
    .enumerate()
    {
        let _ = app.update(crate::Msg::WindowWidth(w as f32));
        app.editor.as_mut().unwrap().side = w >= 1000;
        if i >= 5 {
            act(&mut app, Tools([5, 10, 7, 6, 3, 17][i - 5]));
        }
        if i == 0 {
            act(&mut app, Span(0, 5));
            act(&mut app, Fmt(Format::Highlight(2)));
            act(&mut app, Go(9, false));
            act(&mut app, Tools(1));
            act(&mut app, Field(4, "frost".into()));
            act(&mut app, Find)
        }
        if i == 2 {
            act(&mut app, Tools(1));
            act(&mut app, Go(999, false));
            act(&mut app, Table)
        }
        if i == 3 {
            let p = d.join("compass.png");
            fs::write(&p, crate::ICON).unwrap();
            act(&mut app, Go(0, false));
            act(&mut app, Path(1, Some(p)));
            act(&mut app, Fmt(Format::ImageAlign(1)))
        }
        let size = Size::new(w as f32, h as f32);
        let vp = iced_graphics::Viewport::with_physical_size(Size::new(w, h), 1.);
        let mut ui =
            iced_runtime::UserInterface::build(app.view(), size, Default::default(), &mut renderer);
        ui.draw(
            &mut renderer,
            &crate::ui::theme(),
            &iced_core::renderer::Style { text_color: INK },
            iced_core::mouse::Cursor::Unavailable,
        );
        if let Renderer::Secondary(r) = &mut renderer {
            let mut pm = tiny_skia::Pixmap::new(w, h).unwrap();
            r.draw::<String>(
                &mut pm.as_mut(),
                &mut tiny_skia::Mask::new(w, h).unwrap(),
                &vp,
                &[Rectangle::with_size(size)],
                iced::color!(0x121510),
                &[],
            );
            assert!(pm.data().chunks_exact(4).any(|p| p[0] > 150));
            if std::env::var_os("ESO_PREVIEW_PNG").is_some() {
                for pixel in pm.data_mut().chunks_exact_mut(4) {
                    pixel.swap(0, 2)
                }
                pm.save_png(format!("notes-{w}.png")).unwrap()
            }
        }
    }
    fs::remove_dir_all(d).unwrap()
}

#[test]
fn attachment_round_trip_and_recovery() {
    let (mut app, d) = workspace();
    let txt = d.join("parse.log");
    fs::write(&txt, "Results 1034").unwrap();
    let img = d.join("image.png");
    fs::write(&img, crate::ICON).unwrap();
    let old = app.editor.as_ref().unwrap().session;
    act(&mut app, New);
    act(&mut app, Picked(old, 5, Some(txt.clone())));
    assert!(app.editor.as_ref().unwrap().note().attachments.is_empty());
    act(&mut app, Path(5, Some(txt)));
    act(&mut app, Caption(0, "Results".into()));
    act(&mut app, Path(5, Some(img)));
    act(&mut app, Save);
    let _ = app.update(crate::Msg::Page(0));
    let _ = app.update(crate::Msg::Page(12));
    let e = app.editor.as_ref().unwrap();
    assert_eq!(e.note().attachments[0]["caption"], "Results");
    assert!(matches!(e.inspect(0),Ok(files::Preview::Text(t)) if t=="Results 1034"));
    assert!(matches!(e.inspect(1), Ok(files::Preview::Image(_))));
    act(&mut app, Detach(0));
    act(&mut app, Ask(0));
    assert_eq!(app.editor.as_ref().unwrap().note().attachments.len(), 2);
    act(&mut app, Detach(0));
    act(&mut app, Confirm);
    assert_eq!(
        app.reference.data["notes"][2]["attachments"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    act(&mut app, Ask(2));
    act(&mut app, Confirm);
    act(&mut app, Select(2));
    assert!(app.editor.as_ref().unwrap().inspect(0).is_ok());
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn no_phantom_first_note() {
    let mut e = Editor::workspace(
        &serde_json::json!({"notes":[]}),
        crate::test_support::temp_dir("notes-first"),
    )
    .unwrap();
    send(&mut e, New);
    send(&mut e, Insert("My first note".into()));
    send(&mut e, New);
    assert_eq!(e.book.notes.len(), 2);
    assert_eq!(e.book.notes[0].doc.text(), "My first note");
}
#[test]
fn uncheck_note_item_sound() {
    let (mut app, dir) = workspace();
    let doc = &app.editor.as_ref().unwrap().f.doc;
    let i = (0..=doc.len()).find(|i| doc.block(*i).kind == 6).unwrap();
    crate::sounds::take();
    act(&mut app, Msg::Check(i));
    act(&mut app, Msg::Check(i));
    assert_eq!(crate::sounds::take(), [crate::sounds::Cue::Undo]);
    fs::remove_dir_all(dir).unwrap()
}

#[test]
fn continue_lists_and_leave_on_empty_line() {
    for (kind, next) in [(5, 5), (6, 6), (7, 6)] {
        let mut f = Frame::new(Doc::plain(""));
        f.format(Format::Kind(kind));
        f.insert("First");
        f.insert("\n");
        assert_eq!(f.doc.block(f.cursor).kind, next);
        f.insert("Second");
        if kind == 5 {
            let md = formats::export(&f.doc, "md");
            assert!(md.contains("1. First") && md.contains("2. Second"), "{md}");
        }
        f.insert("\n");
        f.insert("\n");
        assert_eq!(f.doc.block(f.cursor).kind, 0);
    }
}

#[test]
fn notebook_features_roundtrip() {
    use extra::Action as A;
    let (mut a, d) = workspace();
    act(&mut a, Extra(A::Input("Routes".into())));
    act(&mut a, Extra(A::Move));
    act(&mut a, Tools(6));
    act(&mut a, Extra(A::Destination("Routes".into())));
    act(&mut a, Extra(A::Input("Ice".into())));
    act(&mut a, Extra(A::Move));
    act(&mut a, Extra(A::Input("Trial".into())));
    act(&mut a, Extra(A::Template));
    act(&mut a, Extra(A::AddWord("Frostbrew".into())));
    act(&mut a, Extra(A::Bind(1, "d".into())));
    act(&mut a, Save);
    act(&mut a, Field(0, "New title".into()));
    act(&mut a, Tools(11));
    assert_eq!(a.reference.data["notes"][0]["title"], "New title");
    act(&mut a, Extra(A::Restore(0)));
    assert_eq!(
        a.reference.data["notes"][0]["title"],
        "Warden · Frost build"
    );
    let _ = a.update(crate::Msg::Page(0));
    let _ = a.update(crate::Msg::Page(12));
    let e = a.editor.as_ref().unwrap();
    assert_eq!(e.note().folder, "Routes/Ice");
    assert_eq!(e.key(1), "d");
    assert!(extra::command(e.shortcuts(), "s").is_none());
    assert_eq!(a.reference.data["nativeNotebook"]["words"][0], "frostbrew");
    act(&mut a, Extra(A::Use("custom/Trial".into())));
    assert_eq!(a.editor.as_ref().unwrap().note().title, "Trial");
    act(
        &mut a,
        Extra(A::InsertLink("note/n1".into(), "Original".into())),
    );
    act(&mut a, Extra(A::Follow("note/n1".into())));
    let e = a.editor.as_ref().unwrap();
    assert_eq!(e.book.active, 0);
    assert_eq!(e.extra.tabs.len(), 2);
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn drop_and_icon() {
    use extra::Action as A;
    let logo = ::image::load_from_memory(crate::ICON).unwrap().to_rgba8();
    for (x, y) in [(0, 0), (127, 0), (0, 127), (127, 127)] {
        assert_eq!(logo[(x, y)][3], 0)
    }
    assert_eq!(logo[(64, 64)][3], 255);
    let (mut a, d) = workspace();
    let p = d.join("icon.png");
    fs::write(&p, crate::ICON).unwrap();
    for _ in 0..2 {
        act(&mut a, Extra(A::Drop(p.clone())));
    }
    act(&mut a, Extra(A::AttachDrop(true)));
    let e = a.editor.as_ref().unwrap();
    assert_eq!(
        e.f.doc
            .rows()
            .into_iter()
            .filter(|(_, b)| !b.image.is_empty())
            .count(),
        2
    );
    let before = e.f.doc.len();
    fs::write(&p, b"invalid").unwrap();
    act(&mut a, Extra(A::Drop(p)));
    act(&mut a, Extra(A::AttachDrop(true)));
    assert_eq!(a.editor.as_ref().unwrap().f.doc.len(), before);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn focus_restores_previous_window_and_does_not_toggle_back() {
    use extra::Action as A;
    use iced::{futures::StreamExt, window};
    use iced_runtime::{window::Action as W, Action::Window};
    let (mut app, d) = workspace();
    let id = window::Id::unique();
    let size = Size::new(1110., 710.);
    let commands = |task: Task<crate::Msg>| {
        iced::futures::executor::block_on(
            iced_runtime::task::into_stream(task)
                .unwrap()
                .collect::<Vec<_>>(),
        )
    };
    for max in [false, true] {
        act(&mut app, Tools(5));
        act(&mut app, Extra(A::Focus));
        let generation = app.editor.as_ref().unwrap().extra.generation;
        let enter = commands(app.update(crate::Msg::Notes(Extra(A::BeginFocus(
            id, size, max, generation,
        )))));
        assert!(matches!(&enter[..],[Window(W::ChangeMode(i,window::Mode::Fullscreen))] if *i==id));
        assert!(app.editor.as_ref().unwrap().focused());
        let exit = commands(app.update(if max {
            crate::Msg::RestoreWindow(id)
        } else {
            crate::Msg::Notes(Extra(A::ExitFocus))
        }));
        assert!(matches!(&exit[0],Window(W::ChangeMode(i,window::Mode::Windowed)) if *i==id));
        assert!(matches!(&exit[1],Window(W::Maximize(i,b)) if *i==id && *b==max));
        if !max {
            assert!(matches!(&exit[2],Window(W::Resize(i,s)) if *i==id && *s==size))
        }
        act(&mut app, Extra(A::ExitFocus));
        assert!(!app.editor.as_ref().unwrap().focused());
    }
    let fallback = commands(app.update(crate::Msg::RestoreWindow(id)));
    assert!(matches!(
        &fallback[0],
        Window(W::ChangeMode(_, window::Mode::Windowed))
    ));
    fs::remove_dir_all(d).unwrap()
}

#[test]
fn category_folder_filtering_and_dialog_cancel() {
    use extra::Action as A;
    let (mut app, d) = workspace();
    let before = app.reference.data.clone();
    for tool in [6, 17, 3] {
        act(&mut app, Tools(tool));
        act(&mut app, Extra(A::Input("ignored".into())));
        act(&mut app, Tools(0));
        assert_eq!(app.editor.as_ref().unwrap().tool, 0);
        assert_eq!(before, app.reference.data);
    }
    act(&mut app, Tools(17));
    act(&mut app, Extra(A::Input("Dungeon plans".into())));
    act(&mut app, Extra(A::CreateCategory));
    act(&mut app, Tools(6));
    act(&mut app, Extra(A::Input("Bad/name".into())));
    act(&mut app, Extra(A::Move));
    assert_eq!(app.editor.as_ref().unwrap().tool, 6);
    act(&mut app, Extra(A::Input("Trials".into())));
    act(&mut app, Extra(A::Move));
    act(&mut app, Save);
    assert_eq!(app.reference.data["notes"][0]["folder"], "Trials");
    assert_eq!(app.reference.data["notes"][0]["category"], "Dungeon plans");
    act(&mut app, Extra(A::Category(Some("Dungeon plans".into()))));
    let e = app.editor.as_ref().unwrap();
    assert!(e.included(e.note()));
    assert!(!e.included(&e.book.notes[1]));
    act(&mut app, Extra(A::Folder(Some(String::new()))));
    let e = app.editor.as_ref().unwrap();
    assert!(!e.included(e.note()));
    act(&mut app, Extra(A::Folder(Some("Trials".into()))));
    act(&mut app, New);
    let e = app.editor.as_ref().unwrap();
    assert_eq!(e.note().folder, "Trials");
    assert_eq!(e.note().category, "Dungeon plans");
    act(&mut app, Extra(A::ResetFilters));
    let e = app.editor.as_ref().unwrap();
    assert!(e.book.notes.iter().all(|n| e.included(n)));
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn canceled_dialog_retains_the_draft() {
    let mut e = fresh();
    e.f.insert("unsaved");
    let draft = e.f.doc.text();
    let s = e.session;
    send(&mut e, Dialog(0));
    send(&mut e, Dialog(1));
    send(&mut e, Picked(s.wrapping_sub(1), 0, None));
    assert!(e.picking);
    send(&mut e, Picked(s, 0, None));
    assert!(!e.picking);
    send(&mut e, Tools(15));
    send(&mut e, Tools(0));
    assert_eq!(e.f.doc.text(), draft);
}
#[test]
fn import_retains_text_without_unsupported_links() {
    for d in [
        formats::markdown("[Example](custom:local)"),
        formats::html("<p><a href='file:local'>Example</a><script>ignored</script><b>"),
    ] {
        let f = Frame::new(d);
        assert!(f.doc.text().contains("Example"));
        assert!(f.doc.0.iter().all(|a| a.style.link.is_empty()));
        let html = formats::export(&f.doc, "html");
        assert!(!html.contains("href=") && !html.contains("ignored"));
    }
}

#[test]
fn incomplete_html_needs_consent_and_preserves_readable_images() {
    let mut e = fresh();
    let folder = crate::test_support::temp_dir("partial-html");
    let dest = folder.join("out.html");
    fs::write(&dest, "existing").unwrap();
    let mut doc = Doc::plain("\n\n");
    for (atom, name) in doc.0.iter_mut().zip(["good", "missing", "broken"]) {
        atom.end.as_mut().unwrap().image = name.into();
    }
    e.f = Frame::new(doc.clone());
    store::atomic(&store::imgpath(&e.dir, "good"), crate::ICON).unwrap();
    store::atomic(&store::imgpath(&e.dir, "broken"), b"bad").unwrap();
    send(&mut e, Path(4, Some(dest.clone())));
    assert_eq!(e.pending_html.as_ref().unwrap().2, 2);
    send(&mut e, Ask(0));
    assert!(e.pending_html.is_none());
    assert_eq!(fs::read_to_string(&dest).unwrap(), "existing");
    send(&mut e, Path(4, Some(dest.clone())));
    send(&mut e, Confirm);
    assert_eq!(
        fs::read_to_string(&dest).unwrap().matches("<img ").count(),
        1
    );
    assert!(e.status.contains("2 missing"));
    assert_eq!(e.f.doc, doc);
    for key in ["missing", "broken"] {
        store::atomic(&store::imgpath(&e.dir, key), crate::ICON).unwrap();
    }
    send(&mut e, Path(4, Some(dest.clone())));
    assert!(e.pending_html.is_none());
    assert_eq!(
        fs::read_to_string(dest).unwrap().matches("<img ").count(),
        3
    );
    fs::remove_dir_all(folder).unwrap();
    fs::remove_dir_all(e.dir).unwrap();
}

#[test]
fn notes_menu_and_window_focus(){
    let mut e=fresh();
    send(&mut e,New);
    send(&mut e,Insert("Keep this".into()));
    for i in 1..=8{
        send(&mut e,Menu(i));
        assert_eq!(e.menu,i);
        let _=e.view();
        send(&mut e,Menu(i));
        assert_eq!(e.menu,0);
    }
    send(&mut e,Extra(extra::Action::WindowFocus));
    assert!(e.focused() && e.extra.restore.is_none());
    send(&mut e,Extra(extra::Action::ExitFocus));
    assert!(!e.focused());
    send(&mut e,Extra(extra::Action::Compact));
    send(&mut e,Extra(extra::Action::SpellToggle));
    assert!(e.extra.compact() && e.extra.spelling().is_none());
    assert_eq!(e.f.doc.text(),"Keep this");
}

#[test]
fn rc_deleted_note_includes_pending_edits(){
    let (mut app,dir)=workspace();
    act(&mut app,Select(1));
    act(&mut app,Field(0,"Last title".into()));
    act(&mut app,Ask(1));
    act(&mut app,Confirm);
    let entry=&app.reference.data[crate::recovery::BIN][0];
    assert_eq!(entry["row"]["title"],"Last title");
    let key=entry["deleted"].as_str().unwrap().to_owned();
    let _=app.update(crate::Msg::Page(13));
    app.recover_row(crate::recovery::Action::Select(key,false)).unwrap();
    app.recover_row(crate::recovery::Action::Confirm).unwrap();
    assert_eq!(app.reference.data["notes"][1]["title"],"Last title");
    fs::remove_dir_all(dir).unwrap();
}
