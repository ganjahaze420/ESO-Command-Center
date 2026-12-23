use crate::{cycles, setup, store::Result, App, Msg};
use iced::{
    widget::{scrollable, text},
    window, Color, Task, Theme,
};
use serde_json::{json, Value};

pub struct Scheme {
    pub name: &'static str,
    pub bg: Color,
    pub rail: Color,
    pub panel: Color,
    pub edge: Color,
    pub active: Color,
    pub ink: Color,
    pub muted: Color,
    pub gold: Color,
    pub accent: Color,
    pub primary: Color,
}
macro_rules! scheme {
    ($name:literal,$bg:literal,$rail:literal,$panel:literal,$edge:literal,$active:literal,$ink:literal,$muted:literal,$gold:literal,$accent:literal,$primary:literal) => {
        Scheme {
            name: $name,
            bg: iced::color!($bg),
            rail: iced::color!($rail),
            panel: iced::color!($panel),
            edge: iced::color!($edge),
            active: iced::color!($active),
            ink: iced::color!($ink),
            muted: iced::color!($muted),
            gold: iced::color!($gold),
            accent: iced::color!($accent),
            primary: iced::color!($primary),
        }
    };
}
pub static SCHEMES: [Scheme; 7] = [
    scheme!(
        "Murkmire", 0x121510, 0x191e17, 0x1f241c, 0x424b36, 0x39482c, 0xebe4d1, 0xb0ad9b, 0xe0b56b,
        0xa7c481, 0x8ba860
    ),
    scheme!(
        "Winterhold",
        0x0d1523,
        0x121f31,
        0x18283c,
        0x395470,
        0x214564,
        0xe8f2ff,
        0xafc3da,
        0x94def4,
        0x9ecaff,
        0x7cb3ed
    ),
    scheme!(
        "Elsweyr", 0x1e1412, 0x2a1c17, 0x34231e, 0x604535, 0x573420, 0xffefda, 0xceb8a7, 0xffcf7e,
        0xffaf80, 0xf4a364
    ),
    scheme!(
        "Moonshadow",
        0x171222,
        0x211a30,
        0x292138,
        0x524465,
        0x463456,
        0xf4ecff,
        0xc7b8d9,
        0xf2aecb,
        0xcbb0ff,
        0xb494ef
    ),
    scheme!(
        "Summerset",
        0x0b191b,
        0x102225,
        0x162e30,
        0x35595b,
        0x1e494b,
        0xe6f6f1,
        0xaac7c5,
        0xf6cf86,
        0x80dfd1,
        0x63c9bc
    ),
    scheme!(
        "Eastmarch",
        0xf3f9ff,
        0xe2effa,
        0xffffff,
        0x91afc8,
        0xb8e3ff,
        0x102942,
        0x425e75,
        0x154d86,
        0x00577e,
        0x00669c
    ),
    scheme!(
        "High contrast",
        0x000000,
        0x080808,
        0x121212,
        0x9c9c9c,
        0x103744,
        0xffffff,
        0xe2e2e2,
        0xffdf50,
        0x72efff,
        0x63e6ff
    ),
];
pub fn lookup(name: &str) -> &'static Scheme {
    let name = match name {
        "Tamriel" => "Murkmire",
        "Blackreach Caverns" => "Eastmarch",
        _ => name,
    };
    SCHEMES
        .iter()
        .find(|p| p.name == name)
        .unwrap_or(&SCHEMES[0])
}
pub fn palette(t: &Theme) -> &'static Scheme {
    let bg = t.palette().background;
    SCHEMES.iter().find(|p| p.bg == bg).unwrap_or(&SCHEMES[0])
}
impl Scheme {
    pub fn light(&self) -> bool {
        self.name == "Eastmarch"
    }
    // Keep role and quality hues legible on snow without changing saved values.
    pub fn foreground(&self, c: Color) -> Color {
        if !self.light() {
            return self.map(c);
        }
        let value = (c.r * 255.).round() as u32 * 65536
            + (c.g * 255.).round() as u32 * 256
            + (c.b * 255.).round() as u32;
        match value {
            0xe6e2d6 => iced::color!(0x384756),
            0x8fd18f | 0x9de0b3 | 0x9ad19a => iced::color!(0x166239),
            0x79b0ff | 0x9bc9f0 | 0x91bfed | 0x95ccff => iced::color!(0x105791),
            0xc79bff | 0xc9a9ed | 0xc6a4ed | 0xc5b4f8 => iced::color!(0x66339a),
            0xe6b84f | 0xe8c77e => iced::color!(0x805300),
            0xff8c00 => iced::color!(0x9c4100),
            0xf0a29a | 0xf09d96 | 0xff9d94 => iced::color!(0xa12135),
            0x91ded9 => iced::color!(0x00645e),
            _ => self.map(c),
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::custom(
            self.name.into(),
            iced::theme::Palette {
                background: self.bg,
                text: self.ink,
                primary: self.primary,
                success: self.accent,
                danger: if self.light() {
                    iced::color!(0xb12738)
                } else {
                    iced::color!(0xe88469)
                },
            },
        )
    }
    pub fn map(&self, c: Color) -> Color {
        let p = &SCHEMES[0];
        if c == p.gold {
            self.gold
        } else if c == p.accent {
            self.accent
        } else if c == p.ink {
            self.ink
        } else if c == p.muted {
            self.muted
        } else if c == p.panel {
            self.panel
        } else if c == p.bg {
            self.bg
        } else if c == p.edge {
            self.edge
        } else if c == p.active {
            self.active
        } else {
            c
        }
    }
}
pub fn paint(c: Color) -> impl Fn(&Theme) -> text::Style {
    move |theme| text::Style {
        color: Some(palette(theme).foreground(c)),
    }
}
pub struct Draft {
    pub name: String,
    pub acceleration: bool,
    pub compact: bool,
    pub shortcuts: bool,
    pub floating: bool,
    pub task_sounds: bool,
    pub economy_sounds: bool,
    pub volume: u8,
    pub levels: [u8; 4],
    pub intensity: u8,
    pub hidden: Vec<String>,
    pub text_percent: u8,
    pub scale: u8,
    pub confirm_exit: bool,
    pub remember: bool,
    pub options: setup::Setup,
    pub leave: Option<Action>,
}
impl Draft {
    pub fn preview(&self,cue:crate::sounds::Cue)->u8 {
        let on=match crate::sounds::channel(cue) {
            2=>self.options.flags[2],3=>self.economy_sounds,_=>self.task_sounds
        };
        if on && self.options.flags[1] {crate::sounds::gain(self.volume,self.levels,cue)} else {0}
    }
    fn new(v: &Value) -> Self {
        let p = &v["settings"];
        Self {
            name: lookup(p["nativeTheme"].as_str().unwrap_or("")).name.into(),
            acceleration: p["hardwareAcceleration"] != false,
            compact: p["nativeCompact"] == true,
            shortcuts: p["nativeShortcuts"] == true,
            floating: p["showBottomNavigation"] == true && p["nativeShortcuts"] != true,
            task_sounds: p["nativeTaskSounds"] != false,
            economy_sounds: p["nativeEconomySounds"] != false,
            volume: crate::sounds::volume(p),
            levels: crate::sounds::levels(p),
            intensity: p["celebrationIntensity"].as_u64().unwrap_or(100).min(100) as u8,
            hidden: crate::ui::SECTIONS.iter().filter(|id| hidden(p,id)).map(|id| id.to_string()).collect(),
            text_percent: percent(p, "uiText"),
            scale: percent(p, "uiScale"),
            confirm_exit: p["confirmExit"] == true,
            remember: p["rememberWindow"] == true,
            options: setup::Setup::new(v),
            leave: None,
        }
    }
    fn apply(&self, v: &Value) -> Result<Value> {
        let mut next = v.clone();
        let saved = setup::Setup::new(v);
        if self.options.options[..5] != saved.options[..5] || self.options.flags != saved.flags {
            next = self.options.apply(Some(v))?;
            if self.options.options[1..5] != saved.options[1..5]
                || self.options.flags[0] != saved.flags[0]
            {
                if let Some((baseline, _)) = cycles::advance(&next, chrono::Utc::now(), true)? {
                    next = baseline
                }
            }
        }
        if next["settings"].is_null() {
            next["settings"] = json!({})
        }
        if !next["settings"].is_object() {
            return Err("Cannot read settings.".into());
        }
        let p = &mut next["settings"];
        p["nativeTheme"] = json!(lookup(&self.name).name);
        p["hardwareAcceleration"] = json!(self.acceleration);
        p["nativeCompact"] = json!(self.compact);
        p["nativeShortcuts"] = json!(self.shortcuts);
        p["showBottomNavigation"] = json!(self.floating);
        p["nativeTaskSounds"] = json!(self.task_sounds);
        p["nativeEconomySounds"] = json!(self.economy_sounds);
        p["nativeSoundVolume"] = json!(self.volume);
        p["cueLevels"] = json!(self.levels);
        save_confetti(p, self.options.flags[3]);
        p["celebrationIntensity"] = json!(self.intensity);
        p["hiddenSections"] = json!(self.hidden);
        p["uiText"] = json!(self.text_percent);
        p["uiScale"] = json!(self.scale);
        p["confirmExit"] = json!(self.confirm_exit);
        p["rememberWindow"] = json!(self.remember);
        Ok(next)
    }
}
#[derive(Debug, Clone)]
pub enum Action {
    Edit,
    Scheme(String),
    Acceleration(bool),
    Compact(bool),
    Shortcuts(bool),
    Floating(bool),
    TaskSounds(bool),
    EconomySounds(bool),
    Volume(u8),
    Level(usize,u8),
    Intensity(u8),
    Visible(usize,bool),
    ShowAll,
    TextPercent(u8),
    Scale(u8),
    ConfirmExit(bool),
    Remember(bool),
    PreviewSound(crate::sounds::Cue),
    Defaults,
    Set(usize, String),
    Toggle(usize, bool),
    Save,
    Cancel,
    Leave(Option<usize>, Option<window::Id>),
    Keep,
    Discard,
    Top,
}
pub fn percent(p:&Value, key:&str) -> u8 {
    p[key].as_u64().unwrap_or(100).clamp(90,125) as u8
}
pub(crate) fn confetti_enabled(p: &Value) -> bool {
    // Beta 11 saves and backups could suppress confetti with either switch.
    p["achievementConfetti"] != false && p["reduceMotion"] != true
}

pub(crate) fn save_confetti(p: &mut Value, enabled: bool) {
    p["achievementConfetti"] = json!(enabled);
    if let Some(settings) = p.as_object_mut() {
        settings.remove("reduceMotion");
    }
}

pub fn intensity(p: &Value) -> u8 {
    if confetti_enabled(p) {
        p["celebrationIntensity"].as_u64().unwrap_or(100).min(100) as u8
    } else {
        0
    }
}
pub fn hidden(p:&Value, key:&str) -> bool {
    !key.is_empty() && p["hiddenSections"].as_array().is_some_and(|v|v.iter().any(|x| x==key))
}
use Action::*;
impl App {
    pub fn scheme(&self) -> &'static self::Scheme {
        lookup(
            self.prefs
                .as_ref()
                .map(|x| x.name.as_str())
                .or_else(|| self.reference.data["settings"]["nativeTheme"].as_str())
                .unwrap_or(""),
        )
    }
    pub fn section_hidden(&self,i:usize)->bool {
        let key=crate::ui::SECTIONS.get(i).copied().unwrap_or("");
        self.store.native && hidden(&self.reference.data["settings"],key)
    }
    pub fn scale(&self)->f64 {
        self.prefs.as_ref().map_or_else(||percent(&self.reference.data["settings"],"uiScale"),|d|d.scale) as f64/100.
    }
    pub fn compact(&self) -> bool {
        self.prefs.as_ref().map_or(
            self.reference.data["settings"]["nativeCompact"] == true,
            |x| x.compact,
        )
    }
    pub fn shortcuts(&self) -> bool {
        self.prefs.as_ref().map_or(
            self.reference.data["settings"]["nativeShortcuts"] == true,
            |x| x.shortcuts,
        )
    }
    pub fn floating(&self) -> bool {
        self.prefs.as_ref().map_or(
            self.reference.data["settings"]["showBottomNavigation"] == true && !self.shortcuts(),
            |d| d.floating,
        )
    }
    pub fn preference_update(&mut self, a: Action) -> Task<Msg> {
        let top = || {
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        };
        if matches!(a, Top) {
            return top();
        }
        if !self.store.native || self.page != 13 || self.store.blocked {
            return Task::none();
        }
        self.store.notice.clear();
        if matches!(a, Save|Cancel|Discard){self.finder.group=None;}
        if matches!(a, Edit) {
            self.prefs = Some(Draft::new(&self.reference.data));
            self.confirm_restore = false;
            self.tasks.reset = None;
            return top();
        }
        let Some(d) = self.prefs.as_mut() else {
            return Task::none();
        };
        match a {
            Scheme(x) => d.name = lookup(&x).name.into(),
            Acceleration(x) => d.acceleration = x,
            Compact(x) => d.compact = x,
            Shortcuts(x) => {
                d.shortcuts = x;
                if x {
                    d.floating = false
                }
            }
            Floating(x) => {
                d.floating = x;
                if x {
                    d.shortcuts = false
                }
            }
            TaskSounds(x) => d.task_sounds = x,
            EconomySounds(x) => d.economy_sounds = x,
            Volume(n) => d.volume = n.min(100),
            Level(i,v) => if let Some(level)=d.levels.get_mut(i) { *level=v.min(100) },
            Intensity(x) => d.intensity=x.min(100),
            TextPercent(x) => d.text_percent=x.clamp(90,125),
            Scale(x) => d.scale=x.clamp(90,125),
            ConfirmExit(x) => d.confirm_exit=x,
            Remember(x) => d.remember=x,
            ShowAll => d.hidden.clear(),
            Visible(i,show) => if let Some(&key)=crate::ui::SECTIONS.get(i).filter(|key|!key.is_empty()) {
                d.hidden.retain(|k|k!=key);
                if !show {d.hidden.push(key.into())}
            },
            PreviewSound(cue) => {
                if d.preview(cue)>0 {
                    crate::sounds::play(cue, d.preview(cue))
                }
            }
            Defaults => {
                d.name = SCHEMES[0].name.into();
                d.acceleration = true;
                d.text_percent=100;
                d.scale=100;
                d.compact = false;
                d.floating = false;
                d.shortcuts = false
            }
            Set(i, x) => d.options.options[i] = x,
            Toggle(i, x) => d.options.flags[i] = x,
            Cancel => {
                self.prefs = None;
                return top();
            }
            Save => {
                match d.apply(&self.reference.data).and_then(|v| {
                    if v == self.reference.data {
                        Ok(())
                    } else {
                        self.store.commit(&mut self.reference, v)
                    }
                }) {
                    Ok(()) => {
                        self.prefs = None;
                        self.store.notice = "Preferences saved.".into()
                    }
                    Err(x) => self.store.notice = format!("Preferences could not be saved. {x}"),
                }
                return top();
            }
            Leave(..) => {
                d.leave = Some(a);
                return top();
            }
            Keep => {
                d.leave = None;
                return top();
            }
            Discard => {
                let leave = d.leave.take();
                self.prefs = None;
                if let Some(Leave(p, w)) = leave {
                    if let Some(w) = w {
                        return window::close(w);
                    }
                    if let Some(i) = p {
                        return self.update(Msg::Page(i));
                    }
                }
            }
            _ => {}
        }
        Task::none()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};
    fn fresh() -> (App, PathBuf) {
        let mut a = App::default();
        a.setup = None;
        let dir = crate::test_support::temp_dir("pref");
        a.store = crate::store::Store::open(dir.join("workspace-v1.json"), &mut a.reference);
        let mut d: Value = serde_json::from_str(include_str!("../assets/starter.json")).unwrap();
        d["settings"]["marker"] = json!("unrelated");
        d["items"][0]["completed"] = json!(true);
        d["notes"] =
            json!([{"title":"Frost build","content":"**Keep this document**","id":"note1"}]);
        a.store.start(&mut a.reference, d).unwrap();
        let _ = a.update(Msg::Page(13));
        (a, dir)
    }
    fn send(a: &mut App, actions: impl IntoIterator<Item = Action>) {
        for m in actions {
            let _ = a.update(Msg::Pref(m));
        }
    }
    #[test]
    fn cancel_and_leave() {
        let (mut a, dir) = fresh();
        let old = fs::read(&a.store.path).unwrap();
        send(
            &mut a,
            [
                Edit,
                Scheme("Moonshadow".into()),
                Compact(true),
                Shortcuts(true),
            ],
        );
        assert_eq!(a.scheme().name, "Moonshadow");
        assert!(a.compact() && a.shortcuts());
        assert_eq!(fs::read(&a.store.path).unwrap(), old);
        let _ = a.update(Msg::Page(11));
        assert_eq!(a.page, 13);
        send(&mut a, [Keep, Cancel]);
        assert_eq!(a.scheme().name, "Murkmire");
        assert!(!a.compact() && !a.shortcuts());
        send(&mut a, [Edit, Scheme("Summerset".into())]);
        let _ = a.update(Msg::Page(11));
        send(&mut a, [Discard]);
        assert_eq!(a.page, 11);
        assert_eq!(a.scheme().name, "Murkmire");
        assert_eq!(fs::read(&a.store.path).unwrap(), old);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn persistence_and_reset_safety() {
        let (mut a, dir) = fresh();
        let old = a.reference.data.clone();
        send(
            &mut a,
            [
                Edit,
                Scheme("Winterhold".into()),
                Acceleration(false),
                Compact(true),
                Shortcuts(true),
                Set(0, "EU".into()),
                Set(1, "America/Chicago".into()),
                Set(2, "08:00".into()),
                Set(3, "Monday".into()),
                Toggle(1, false),
                Toggle(3, false),
                Save,
            ],
        );
        assert!(a.prefs.is_none(), "{}", a.store.notice);
        let mut r = crate::data::Reference {
            data: Value::Null,
            origin: String::new(),
            warning: String::new(),
        };
        let _ = crate::store::Store::open(a.store.path.clone(), &mut r);
        assert_eq!(r.data, a.reference.data);
        let v = &r.data;
        let p = &v["settings"];
        assert_eq!(p["nativeTheme"], "Winterhold");
        assert_eq!(p["hardwareAcceleration"], false);
        assert_eq!(p["server"], "EU");
        assert_eq!(p["timeZone"], "America/Chicago");
        assert_eq!(p["weeklyResetDayUTC"], 1);
        assert_eq!(p["dailyResetHourUTC"], 8);
        assert_eq!(v["soundEnabled"], false);
        assert_eq!(p["achievementConfetti"], false);
        assert_eq!(p["marker"], "unrelated");
        assert_eq!(v["items"], old["items"]);
        assert_eq!(v["notes"], old["notes"]);
        assert!(cycles::advance(v, chrono::Utc::now(), false)
            .unwrap()
            .is_none());
        send(&mut a, [Edit, Defaults, Save]);
        assert_eq!(a.scheme().name, "Murkmire");
        assert!(!a.compact());
        assert_eq!(a.reference.data["settings"]["timeZone"], "America/Chicago");
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn volume_save_cancel_and_silence() {
        use crate::sounds::{notify, take, Cue};
        let (mut app, dir) = fresh();
        take();
        send(
            &mut app,
            [
                Edit,
                Toggle(1, true),
                Volume(0),
                PreviewSound(Cue::Goal),
                Save,
            ],
        );
        notify(&app.reference.data, Cue::Income);
        assert!(take().is_empty());
        send(
            &mut app,
            [Edit, Volume(37), Save, Edit, Volume(89), Cancel, Edit],
        );
        assert_eq!(app.prefs.as_ref().unwrap().volume, 37);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn sound_previews_are_isolated() {
        use crate::sounds::{take, Cue};
        let (mut a, dir) = fresh();
        take();
        let old = a.reference.data.clone();
        send(
            &mut a,
            [
                Edit,
                Toggle(1, true),
                PreviewSound(Cue::Income),
                Toggle(1, false),
                PreviewSound(Cue::Expense),
            ],
        );
        assert_eq!(take(), [Cue::Income]);
        assert_eq!(a.reference.data, old);
        send(&mut a, [Toggle(1, true), EconomySounds(false), Save]);
        assert_eq!(a.reference.data["settings"]["nativeEconomySounds"], false);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn navigation_and_sound_persist() {
        let (mut a, dir) = fresh();
        send(
            &mut a,
            [
                Edit,
                Shortcuts(true),
                Floating(true),
                TaskSounds(false),
                Save,
            ],
        );
        assert!(a.floating() && !a.shortcuts());
        assert_eq!(a.reference.data["settings"]["nativeTaskSounds"], false);
        send(&mut a, [Edit, Shortcuts(true)]);
        assert!(a.shortcuts() && !a.floating());
        send(&mut a, [Cancel]);
        assert!(a.floating() && !a.shortcuts());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn stale_settings() {
        let (mut a, dir) = fresh();
        send(&mut a, [Edit, Scheme("High contrast".into())]);
        let mut v = a.reference.data.clone();
        v["other"] = json!(42);
        fs::write(&a.store.path, v.to_string()).unwrap();
        send(&mut a, [Save]);
        assert!(a.prefs.is_some());
        assert!(a.store.notice.contains("could not be saved"));
        assert_eq!(fs::read_to_string(&a.store.path).unwrap(), v.to_string());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn eastmarch_upgrade_and_contrast() {
        let s = lookup("Blackreach Caverns");
        assert_eq!(s.name, "Eastmarch");
        let luminance = |c: Color| {
            let [r, g, b, _] = c.into_linear();
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        for bg in [s.bg, s.panel, s.rail] {
            for fg in [s.ink, s.gold, s.accent, s.muted, s.primary] {
                assert!((luminance(bg) + 0.05) / (luminance(fg) + 0.05) >= 4.5);
            }
        }
        assert!((luminance(s.active) + 0.05) / (luminance(s.accent) + 0.05) >= 4.5);
    }
    #[test]
    fn semantic_colors() {
        for s in &SCHEMES {
            assert_eq!(palette(&s.theme()).name, s.name);
            for c in [
                0xe6e2d6, 0x8fd18f, 0x79b0ff, 0xc79bff, 0xe6b84f, 0xff8c00, 0x9bc9f0, 0xf0a29a,
                0x9de0b3,
            ] {
                let v = Color::from_rgb8((c >> 16) as u8, (c >> 8) as u8, c as u8);
                assert_eq!(s.map(v), v)
            }
        }
        assert_eq!(lookup("Tamriel").name, "Murkmire");
        assert_eq!(lookup("unknown").name, "Murkmire")
    }
    #[test]
    fn screens() {
        use iced::{Pixels, Rectangle, Renderer, Size};
        let (mut app, dir) = fresh();
        let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
            crate::typography::test_font(),
            Pixels(16.),
        ));
        for (index, s) in SCHEMES.iter().enumerate() {
            let _ = app.update(Msg::Page(13));
            send(
                &mut app,
                [
                    Edit,
                    Scheme(s.name.into()),
                    Compact(index % 2 == 1),
                    TextPercent(if index%2==0 {125}else{100}),
                    Shortcuts(true),
                ],
            );
            for (w, h, page) in [
                (960, 1650, 13),
                (1440, 900, 13),
                (900, 660, 13),
                (1440, 900, [2, 0, 11, 12, 6, 0, 9][index]),
            ] {
                if h == 1650 && index != 0 {
                    continue;
                }
                if page != 13 {
                    send(&mut app, [Save]);
                    let _ = app.update(Msg::Page(page));
                }
                let _ = app.update(Msg::WindowWidth(w as f32));
                let size = Size::new(w as f32, h as f32);
                let vp = iced_graphics::Viewport::with_physical_size(Size::new(w, h), 1.);
                let mut ui = iced_runtime::UserInterface::build(
                    app.view(),
                    size,
                    Default::default(),
                    &mut renderer,
                );
                ui.draw(
                    &mut renderer,
                    &app.scheme().theme(),
                    &iced_core::renderer::Style { text_color: s.ink },
                    iced_core::mouse::Cursor::Unavailable,
                );
                if let Renderer::Secondary(r) = &mut renderer {
                    let mut pm = tiny_skia::Pixmap::new(w, h).unwrap();
                    r.draw::<String>(
                        &mut pm.as_mut(),
                        &mut tiny_skia::Mask::new(w, h).unwrap(),
                        &vp,
                        &[Rectangle::with_size(size)],
                        s.bg,
                        &[],
                    );
                    assert!(pm.data().chunks_exact(4).any(|p| p[0] > 150));
                    if std::env::var_os("ESO_PREVIEW_PNG").is_some() {
                        for px in pm.data_mut().chunks_exact_mut(4) {
                            px.swap(0, 2)
                        }
                        pm.save_png(format!("theme-{index}-{page}-{w}.png"))
                            .unwrap()
                    }
                }
            }
        }
        fs::remove_dir_all(dir).unwrap()
    }
}

#[test]
fn accessibility_preferences_round_trip() {
    let v = setup::fresh();
    let mut d = Draft::new(&v);
    d.levels=[20,40,60,80];
    d.options.flags[3] = false;
    d.intensity=35;
    d.scale=110;
    d.text_percent=120;
    d.confirm_exit=true;
    d.remember=true;
    d.hidden.push("economy".into());
    let next=d.apply(&v).unwrap();
    let s=&next["settings"];
    assert!(!crate::dashboard::visible(s,"economy"));
    assert!(!crate::dashboard::visible(s,"gold_goal"));
    assert!(crate::dashboard::visible(s,"daily_summary"));
    assert_eq!(intensity(s),0);
    let mut restored=Draft::new(&next);
    assert_eq!(restored.levels,d.levels);
    assert_eq!(crate::sounds::gain(50,restored.levels,crate::sounds::Cue::Goal),20);
    assert_eq!((restored.scale,restored.text_percent),(110,120));
    assert!(restored.confirm_exit && restored.remember);
    restored.options.flags[3] = true;
    restored.hidden.clear();
    let after=restored.apply(&next).unwrap();
    assert_eq!(intensity(&after["settings"]),35);
    assert_eq!(after["settings"]["nativeWidgets"],v["settings"]["nativeWidgets"]);
}

#[test]
fn legacy_confetti_preferences_survive_save_and_reenable() {
    assert_eq!(intensity(&json!({})), 100);
    assert_eq!(intensity(&json!({"celebrationIntensity": 0})), 0);
    for (show, reduce, enabled) in [
        (true, true, false),
        (true, false, true),
        (false, true, false),
        (false, false, false),
    ] {
        let mut v = setup::fresh();
        v["settings"]["achievementConfetti"] = json!(show);
        v["settings"]["reduceMotion"] = json!(reduce);
        v["settings"]["celebrationIntensity"] = json!(35);
        let draft = Draft::new(&v);
        assert_eq!(draft.options.flags[3], enabled);
        assert_eq!(intensity(&v["settings"]), if enabled { 35 } else { 0 });
        let saved = draft.apply(&v).unwrap();
        assert!(saved["settings"].get("reduceMotion").is_none());
        assert_eq!(saved["settings"]["achievementConfetti"], enabled);
        let mut reopened = Draft::new(&saved);
        assert_eq!(reopened.intensity, 35);
        assert_eq!(reopened.options.flags[3], enabled);
        reopened.options.flags[3] = true;
        assert_eq!(intensity(&reopened.apply(&saved).unwrap()["settings"]), 35);
    }
}
