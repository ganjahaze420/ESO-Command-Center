use crate::{
    companions::{rows, val},
    economy::timezone,
    store::Result,
    App, Msg,
};
use chrono::{DateTime, NaiveDateTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;
use iced::{widget::scrollable, window, Task};
use serde_json::{json, Value};
use std::sync::LazyLock;
pub static DATA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/crafting.json")).unwrap());
pub static PRODUCTS: LazyLock<Vec<Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/alchemy-recipes.json")).unwrap());
pub static GLYPHS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/enchanting-glyphs.json")).unwrap()
});
pub const TRADES: [&str; 4] = [
    "Blacksmithing",
    "Clothier",
    "Woodworking",
    "Jewelry Crafting",
];
pub const STAGES: [&str; 4] = ["In progress", "Scheduled", "Completed", "Check dates"];
pub fn names(v: &Value) -> Vec<&str> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}
pub fn mix(chosen: &[&str]) -> Vec<&'static str> {
    let reagents = rows(&DATA, "alchemyReagents");
    let mut picks = chosen
        .iter()
        .filter_map(|name| reagents.iter().find(|r| r[0] == *name));
    let Some(first) = picks.next() else {
        return vec![];
    };
    let mut traits = names(&first[1]);
    for r in picks {
        traits.retain(|t| names(&r[1]).contains(t))
    }
    traits
}
pub fn recipes<'a>(p: &'a Value, chosen: &[&str]) -> Vec<&'a Value> {
    rows(p, "recipes")
        .iter()
        .filter(|r| chosen.iter().all(|n| names(&r["reagents"]).contains(n)))
        .collect()
}
pub fn matches_glyph(g: &Value, essence: &str, potency: &str) -> bool {
    (essence.is_empty() || g["runes"][0] == essence)
        && (potency.is_empty() || g["runes"][1] == potency)
}
pub fn parse_time(x: &str, tz: Tz) -> Option<DateTime<Utc>> {
    if let Ok(t) = DateTime::parse_from_rfc3339(x) {
        return Some(t.with_timezone(&Utc));
    }
    let raw = x.trim().replace('T', " ");
    let local = NaiveDateTime::parse_from_str(&raw, "%Y-%m-%d %H:%M:%S%.f")
        .or_else(|_| NaiveDateTime::parse_from_str(&raw, "%Y-%m-%d %H:%M"))
        .ok()?;
    tz.from_local_datetime(&local)
        .earliest()
        .map(|t| t.with_timezone(&Utc))
}
pub fn local_time(x: DateTime<Utc>, tz: Tz) -> String {
    x.with_timezone(&tz).format("%Y-%m-%d %H:%M").to_string()
}
pub fn countdown(seconds: i64) -> String {
    let n = seconds.max(0);
    format!(
        "{}d {:02}h {:02}m {:02}s",
        n / 86400,
        n / 3600 % 24,
        n / 60 % 60,
        n % 60
    )
}
fn hours(v: &Value) -> String {
    v.as_str().map(String::from).unwrap_or_else(|| {
        if v.is_number() {
            v.to_string()
        } else {
            String::new()
        }
    })
}
pub struct Timer {
    pub stage: usize,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub progress: f32,
    pub remaining: i64,
}
pub fn timer(v: &Value, tz: Tz, now: DateTime<Utc>) -> Option<Timer> {
    let start = parse_time(val(v, "started"), tz)?;
    let h = hours(&v["durationHours"]).trim().parse::<f64>().ok()?;
    if !h.is_finite() || h < 0. {
        return None;
    }
    let len = TimeDelta::try_seconds((h * 3600.).round() as i64)?;
    let end = start.checked_add_signed(len)?;
    let stage = if now < start {
        1
    } else if now >= end {
        2
    } else {
        0
    };
    let progress = if stage == 2 {
        100.
    } else if stage == 1 {
        0.
    } else {
        100. * (now - start).num_seconds() as f32 / len.num_seconds() as f32
    };
    let remaining = if stage == 1 { start } else { end };
    Some(Timer {
        stage,
        start,
        end,
        progress,
        remaining: (remaining - now).num_seconds()
            + i64::from(
                remaining > now
                    && remaining.timestamp_subsec_nanos() != now.timestamp_subsec_nanos(),
            ),
    })
}
pub fn owner<'a>(v: &'a Value, d: &'a Value) -> &'a str {
    rows(d, "characters")
        .iter()
        .find(|c| c["id"] == v["characterId"])
        .map(|c| val(c, "name"))
        .filter(|x| !x.is_empty())
        .unwrap_or_else(|| match val(v, "character") {
            "" => "Account-wide",
            name => name,
        })
}
pub fn entries<'a>(
    d: &'a Value,
    now: DateTime<Utc>,
    who: &str,
) -> Vec<(usize, &'a Value, Option<Timer>)> {
    let zone = timezone(d);
    let mut all = rows(d, "research")
        .iter()
        .enumerate()
        .filter(|(_, v)| crate::tasks::matches_character(v, who))
        .map(|(i, v)| (i, v, timer(v, zone, now)))
        .collect::<Vec<_>>();
    all.sort_by_key(|(_, _, t)| {
        t.as_ref()
            .map(|x| {
                (
                    x.stage,
                    if x.stage == 2 {
                        -x.end.timestamp()
                    } else if x.stage == 1 {
                        x.start.timestamp()
                    } else {
                        x.end.timestamp()
                    },
                )
            })
            .unwrap_or((3, 0))
    });
    all
}
#[derive(Clone, Debug)]
pub enum Action {
    AutoRemove(bool),
    Tab(usize),
    GoResearch,
    Filter(&'static str, String),
    Clear,
    Expand(usize),
    Edit(Option<usize>),
    Set(&'static str, String),
    Save,
    Delete(usize),
    Confirm,
    Cancel,
    Leave(Option<usize>, Option<window::Id>),
    Discard,
    Keep,
}
use Action::*;
#[derive(Default)]
pub struct State {
    pub tab: usize,
    pub filters: Value,
    pub open: Option<usize>,
    pub draft: Value,
    original: Value,
    index: Option<usize>,
    pub delete: Option<usize>,
    pub leave: Option<Action>,
    pub error: String,
}
impl State {
    pub fn editing(&self) -> bool {
        self.draft.is_object()
    }
    pub fn filter(&self, k: &str) -> &str {
        val(&self.filters, k)
    }
    fn close(&mut self) {
        self.draft = Value::Null;
        self.original = Value::Null;
        self.index = None;
        self.delete = None;
        self.leave = None
    }
    fn edit(&mut self, d: &Value, i: Option<usize>) -> Result<()> {
        let tz = timezone(d);
        let mut v = if let Some(i) = i {
            rows(d, "research")
                .get(i)
                .ok_or("Research unavailable.")?
                .clone()
        } else {
            json!({"craft":TRADES[0],"characterId":"","started":local_time(Utc::now(),tz),"durationHours":6,"status":"In progress"})
        };
        self.original = v.clone();
        self.index = i;
        if let Some(t) = parse_time(val(&v, "started"), tz) {
            v["started"] = json!(local_time(t, tz))
        }
        if val(&v, "characterId").is_empty() {
            if let Some(c) = rows(d, "characters")
                .iter()
                .find(|c| c["name"] == v["character"])
            {
                v["characterId"] = c["id"].clone()
            }
        }
        v["durationHours"] = json!(hours(&v["durationHours"]));
        self.draft = v;
        Ok(())
    }
    fn save(&self, d: &Value) -> Result<Value> {
        let tz = timezone(d);
        let mut v = self.draft.clone();
        if val(&v, "trait").trim().is_empty() {
            return Err("Enter the trait you are researching.".into());
        }
        for k in ["trait", "item"] {
            v[k] = json!(val(&v, k).trim())
        }
        let h = val(&v, "durationHours")
            .trim()
            .parse::<f64>()
            .map_err(|_| "Enter a duration in hours. Use 0.5 for 30 minutes.")?;
        if !h.is_finite() || h * 3600. < 1. {
            return Err("Duration must be at least one second.".into());
        }
        v["durationHours"] = json!(h);
        let prior = parse_time(val(&self.original, "started"), tz);
        let start = prior
            .filter(|t| local_time(*t, tz) == v["started"])
            .or_else(|| parse_time(val(&v, "started"), tz))
            .ok_or("Enter a valid local start time outside a daylight-saving gap.")?;
        if prior != Some(start) || self.index.is_none() {
            v["started"] = json!(start.to_rfc3339())
        } else {
            v["started"] = self.original["started"].clone()
        }
        let t = timer(&v, tz, Utc::now()).ok_or("Duration is too large.")?;
        v["status"] = json!(STAGES[t.stage]);
        if val(&v, "characterId").is_empty() {
            v["character"] = json!("Account-wide")
        } else {
            v["character"] = json!(owner(&v, d))
        }
        if val(&v, "id").is_empty() {
            v["id"] = json!(format!(
                "res_{}",
                Utc::now().timestamp_nanos_opt().unwrap_or_default()
            ))
        }
        let mut next = d.clone();
        if next["research"].is_null() {
            next["research"] = json!([])
        }
        let rs = next["research"]
            .as_array_mut()
            .ok_or("Invalid research data.")?;
        if let Some(i) = self.index {
            if rs.get(i) != Some(&self.original) {
                return Err("The original entry changed. Reopen it.".into());
            }
            rs[i] = v
        } else {
            rs.push(v)
        }
        Ok(next)
    }
    fn act(&mut self, app: &mut App, a: Action) -> Result<Task<Msg>> {
        let top = || {
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        };
        self.error.clear();
        if !app.store.blocked {
            app.store.notice.clear()
        }
        match a {
            AutoRemove(enabled) => {
                let mut next = app.reference.data.clone();
                next["settings"]["nativeAutoRemoveResearch"] = json!(enabled);
                app.store.write_workspace(&mut app.reference, next, false)?;
                self.filters["stage"] = json!("");
                return Ok(Task::none());
            }
            Tab(n) => {
                self.tab = n;
                self.filters = Value::Null;
                self.open = None;
                self.close()
            }
            GoResearch => {
                self.tab = 0;
                let stage = if app.reference.data["settings"]["nativeAutoRemoveResearch"] == false {
                    ""
                } else {
                    "In progress"
                };
                self.filters = json!({"who":app.tasks.who,"stage":stage});
                self.close();
                return Ok(app.update(Msg::Page(9)));
            }
            Filter(k, x) => {
                if k == "mode" {
                    self.filters = Value::Null;
                }
                self.filters[k] = json!(x);
                self.open = None;
                return Ok(Task::none());
            }
            Clear => {
                self.filters = json!({"mode":self.filter("mode")});
                self.open = None
            }
            Expand(i) => {
                self.open = if self.open == Some(i) { None } else { Some(i) };
                return Ok(Task::none());
            }
            Edit(i) => self.edit(&app.reference.data, i)?,
            Set(k, v) => {
                self.draft[k] = json!(v);
                return Ok(Task::none());
            }
            Save => {
                let next = self.save(&app.reference.data)?;
                app.store.commit(&mut app.reference, next)?;
                self.close();
                self.filters = Value::Null;
                app.store.notice = "Research saved.".into()
            }
            Delete(i) => self.delete = Some(i),
            Confirm => {
                let i = self.delete.ok_or("No research selected.")?;
                let mut next = app.reference.data.clone();
                let list = next["research"]
                    .as_array_mut()
                    .filter(|v| i < v.len())
                    .ok_or("Research unavailable.")?;
                list.remove(i);
                app.store.commit(&mut app.reference, next)?;
                self.close();
                app.store.notice = "Research removed.".into()
            }
            Cancel => self.close(),
            Leave(..) => self.leave = Some(a),
            Keep => self.leave = None,
            Discard => {
                let leave = self.leave.take();
                self.close();
                if let Some(Leave(page, id)) = leave {
                    if let Some(id) = id {
                        return Ok(window::close(id));
                    }
                    if let Some(i) = page {
                        return Ok(app.update(Msg::Page(i)));
                    }
                }
            }
        }
        Ok(top())
    }
}
impl App {
    pub fn craft_update(&mut self, a: Action) -> Task<Msg> {
        if !self.store.native || !(self.page == 9 || self.page == 0 && matches!(a, GoResearch)) {
            return Task::none();
        }
        let mut st = std::mem::take(&mut self.crafting);
        let t = st.act(self, a).unwrap_or_else(|e| {
            st.error = e;
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        });
        self.crafting = st;
        t
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};
    fn fresh() -> (App, PathBuf) {
        let mut a = App::default();
        a.setup = None;
        let dir = std::env::temp_dir().join(format!(
            "craft-{}",
            Utc::now().timestamp_nanos_opt().unwrap()
        ));
        a.store = crate::store::Store::open(dir.join("workspace-v1.json"), &mut a.reference);
        let data = json!({"schemaVersion":1,"characters":[{"id":"one","name":"Test Adventurer","server":"NA"}],"items":[],"settings":{"timeZone":"America/New_York","nativeWidgetOrder":["research"]},"research":[
 {"id":"r1","trait":"Divines","item":"Chest","craft":"Clothier","characterId":"one","started":(Utc::now()-TimeDelta::hours(2)).to_rfc3339(),"durationHours":6,"extra":"keep"},
 {"id":"r2","trait":"Infused","item":"Ring","craft":"Jewelry Crafting","characterId":"","started":(Utc::now()-TimeDelta::hours(12)).to_rfc3339(),"durationHours":6}]});
        a.store.start(&mut a.reference, data).unwrap();
        let _ = a.update(Msg::Page(9));
        (a, dir)
    }
    fn send(app: &mut App, actions: impl IntoIterator<Item = Action>) {
        for a in actions {
            let _ = app.update(Msg::Craft(a));
        }
    }
    #[test]
    fn research_round_trip() {
        let (mut a, dir) = fresh();
        let saved = a.reference.data.clone();
        send(&mut a, [Edit(Some(0)), Set("item", "Robe".into()), Save]);
        let r = &a.reference.data["research"][0];
        assert_eq!(r["id"], "r1");
        assert_eq!(r["item"], "Robe");
        assert_eq!(r["extra"], "keep");
        assert_eq!(r["started"], saved["research"][0]["started"]);
        assert_eq!(r["character"], "Test Adventurer");
        send(&mut a, [Edit(None), Save]);
        assert!(a.crafting.editing());
        assert!(!a.crafting.error.is_empty());
        send(
            &mut a,
            [
                Set("trait", "Precise".into()),
                Set("durationHours", "0.5".into()),
                Set("started", "2026-03-08 02:10".into()),
                Save,
            ],
        );
        assert!(a.crafting.editing());
        send(&mut a, [Set("started", "2026-03-08 01:50".into()), Save]);
        assert_eq!(a.reference.data["research"][2]["durationHours"], 0.5);
        let mut r = crate::data::Reference {
            data: Value::Null,
            origin: String::new(),
            warning: String::new(),
        };
        let _ = crate::store::Store::open(a.store.path.clone(), &mut r);
        assert_eq!(r.data, a.reference.data);
        send(&mut a, [Delete(0), Cancel]);
        assert_eq!(a.reference.rows("research").len(), 3);
        send(&mut a, [Delete(0), Confirm]);
        assert_eq!(a.reference.rows("research").len(), 2);
        assert_eq!(a.reference.data["research"][0]["id"], "r2");
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn time_boundaries() {
        let zone = "America/New_York".parse::<Tz>().unwrap();
        let v = json!({"started":"2026-03-08T01:50","durationHours":0.5});
        let start = parse_time("2026-03-08T06:50:00Z", zone).unwrap();
        let t = timer(&v, zone, start).unwrap();
        assert_eq!(t.stage, 0);
        assert_eq!(t.remaining, 1800);
        assert_eq!(local_time(t.end, zone), "2026-03-08 03:20");
        assert_eq!(timer(&v, zone, t.end).unwrap().stage, 2);
        assert_eq!(
            timer(&v, zone, start - TimeDelta::seconds(1))
                .unwrap()
                .stage,
            1
        );
        assert!(timer(&json!({"started":"bad"}), zone, start).is_none());
        assert_eq!(countdown(90123), "1d 01h 02m 03s")
    }
    #[test]
    fn dashboard_filter_and_discard() {
        let (mut app, dir) = fresh();
        let d = &app.reference.data;
        assert_eq!(entries(d, Utc::now(), "another").len(), 1);
        let _ = app.update(Msg::Page(0));
        app.tasks.who = "one".into();
        send(&mut app, [GoResearch]);
        assert_eq!(app.page, 9);
        assert_eq!(app.crafting.filter("stage"), "In progress");
        assert_eq!(app.crafting.filter("who"), "one");
        send(&mut app, [Edit(None)]);
        let _ = app.update(Msg::Page(11));
        assert_eq!(app.page, 9);
        send(&mut app, [Keep]);
        assert!(app.crafting.editing());
        let _ = app.update(Msg::Page(11));
        send(&mut app, [Discard]);
        assert_eq!(app.page, 11);
        assert!(!app.crafting.editing());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn recipe_index() {
        assert_eq!(PRODUCTS.len(), 40);
        let mut count = 0;
        for p in PRODUCTS.iter() {
            for r in rows(p, "recipes") {
                let ns = names(&r["reagents"]);
                assert!(!ns.is_empty());
                assert!(ns.iter().all(|x| rows(&DATA, "alchemyReagents")
                    .iter()
                    .any(|item| item[0] == *x)));
                assert!(recipes(p, &ns).contains(&r));
                count += 1
            }
        }
        assert_eq!(count, 165);
        assert!(mix(&["Columbine", "Bugloss"]).contains(&"Restore Health"));
        assert!(recipes(&PRODUCTS[0], &["Columbine"]).is_empty());
    }
    #[test]
    fn rune_index() {
        assert_eq!(GLYPHS.len(), 36);
        for g in GLYPHS.iter() {
            let ns = names(&g["runes"]);
            assert!(matches_glyph(g, ns[0], ns[1]));
            assert!(rows(&DATA, "essence").iter().any(|r| r[0] == ns[0]));
            assert!(rows(&DATA, "potency")
                .iter()
                .any(|r| r[0] == ns[1] || r[1] == ns[1]))
        }
        assert!(GLYPHS
            .iter()
            .any(|g| matches_glyph(g, "Makko", "Itade") && g["slot"] == "Weapon"))
    }
    #[test]
    fn screens() {
        use iced::{Pixels, Rectangle, Renderer, Size};
        let (mut app, dir) = fresh();
        let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
            crate::typography::test_font(),
            Pixels(16.),
        ));
        for (screen, actions) in [
            ("research", vec![]),
            ("form", vec![Edit(Some(0))]),
            ("recipes", vec![Cancel, Tab(1), Expand(0)]),
            (
                "mix",
                vec![
                    Filter("mode", "1".into()),
                    Filter("a", "Columbine".into()),
                    Filter("b", "Bugloss".into()),
                ],
            ),
            ("solvents", vec![Filter("mode", "3".into())]),
            ("glyphs", vec![Tab(2)]),
            (
                "finder",
                vec![
                    Filter("mode", "1".into()),
                    Filter("essence", "Makko".into()),
                ],
            ),
            ("directory", vec![Filter("mode", "2".into())]),
            ("dashboard", vec![]),
        ] {
            send(&mut app, actions);
            if screen == "dashboard" {
                let _ = app.update(Msg::Page(0));
            }
            for (w, h) in [(900, 660), (1440, 900)] {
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
                    &crate::ui::theme(),
                    &iced_core::renderer::Style {
                        text_color: iced::color!(0xebe4d1),
                    },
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
                        for px in pm.data_mut().chunks_exact_mut(4) {
                            px.swap(0, 2)
                        }
                        pm.save_png(format!("craft-{screen}-{w}.png")).unwrap()
                    }
                }
            }
        }
        fs::remove_dir_all(dir).unwrap()
    }
}
