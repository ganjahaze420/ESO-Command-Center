use crate::{characters::Form, store::Result, App};
use serde_json::{json, Value};
pub const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
pub const ZONES: [(&str, &str); 7] = [
    ("America/New_York", "Eastern Time (ET)"),
    ("America/Chicago", "Central Time (CT)"),
    ("America/Denver", "Mountain Time (MT)"),
    ("America/Los_Angeles", "Pacific Time (PT)"),
    ("America/Anchorage", "Alaska Time (AKT)"),
    ("Pacific/Honolulu", "Hawaii-Aleutian Time (HAT)"),
    ("UTC", "Coordinated Universal Time (UTC)"),
];
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Zone<'a>(pub &'a str);
impl std::fmt::Display for Zone<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some((_, label)) = ZONES.iter().find(|(id, _)| *id == self.0) {
            f.write_str(label)
        } else {
            f.write_str(&self.0.replace('_', " "))
        }
    }
}
pub fn zone(p: &Value) -> Zone<'_> {
    Zone(
        ["timeZone", "resetTimeZone"]
            .into_iter()
            .filter_map(|k| p[k].as_str())
            .find(|id| !id.is_empty())
            .unwrap_or(ZONES[0].0),
    )
}
pub const FLAGS: [&str; 4] = [
    "autoReset",
    "soundEnabled",
    "achievementSound",
    "achievementConfetti",
];
#[derive(Debug, Clone)]
pub enum Action {
    Open,
    Close,
    Next,
    Back,
    Set(usize, String),
    Toggle(usize, bool),
    Add,
    Remove(usize),
    Finish,
}
pub struct Setup {
    pub step: usize,
    pub options: [String; 8],
    pub flags: [bool; 4],
    pub additions: Vec<Form>,
}
pub(crate) fn fresh() -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../assets/starter.json")).unwrap();
    v["items"] = json!([]);
    v["notes"] = json!([]);
    v
}
impl Setup {
    pub fn new(data: &Value) -> Self {
        let p = &data["settings"];
        let hour =
            |k: &str, d: u64| format!("{:02}:00", p[k].as_u64().filter(|h| *h < 24).unwrap_or(d));
        let server = p["server"].as_str().unwrap_or("NA").to_string();
        Self {
            step: 0,
            options: [
                server.clone(),
                zone(p).0.to_owned(),
                hour("dailyResetHourUTC", 1),
                DAYS[p["weeklyResetDayUTC"]
                    .as_u64()
                    .filter(|i| *i < 7)
                    .unwrap_or(2) as usize]
                    .into(),
                hour("weeklyResetHourUTC", 5),
                String::new(),
                String::new(),
                server,
            ],
            flags: FLAGS.map(|k| {
                if k == "soundEnabled" {
                    data[k] != false
                } else if k == "achievementConfetti" {
                    crate::appearance::confetti_enabled(p)
                } else {
                    p[k] != false
                }
            }),
            additions: vec![],
        }
    }
    pub fn initial() -> Self {
        Self::new(&fresh())
    }
    fn add(&mut self) -> Result<()> {
        if self.options[5].trim().is_empty() {
            return Err("Enter a name or clear the class to skip this character.".into());
        }
        let mut f = Form::new(&Value::Null, None).unwrap();
        f.values[..3].clone_from_slice(&self.options[5..8]);
        self.additions.push(f);
        self.options[5].clear();
        self.options[6].clear();
        Ok(())
    }
    pub(crate) fn apply(&self, source: Option<&Value>) -> Result<Value> {
        let mut v = source.cloned().unwrap_or_else(fresh);
        if v["settings"].is_null() {
            v["settings"] = json!({})
        }
        if !v["settings"].is_object() {
            return Err("Settings could not be read.".into());
        }
        let p = &mut v["settings"];
        p["server"] = json!(self.options[0]);
        for k in ["timeZone", "resetTimeZone"] {
            p[k] = json!(self.options[1])
        }
        for (k, i) in [("dailyResetHourUTC", 2), ("weeklyResetHourUTC", 4)] {
            let h = self.options[i]
                .split(':')
                .next()
                .and_then(|n| n.parse::<u8>().ok())
                .filter(|n| *n < 24)
                .ok_or("Invalid hour")?;
            p[k] = json!(h);
        }
        p["weeklyResetDayUTC"] = json!(DAYS
            .iter()
            .position(|d| *d == self.options[3])
            .ok_or("Invalid day")?);
        for (i, key) in FLAGS.iter().enumerate() {
            if *key == "achievementConfetti" {
                crate::appearance::save_confetti(p, self.flags[i]);
            } else if i != 1 {
                p[*key] = json!(self.flags[i])
            }
        }
        v["soundEnabled"] = json!(self.flags[1]);
        v["setupCompleted"] = json!(true);
        for f in &self.additions {
            v = f.apply(&v)?
        }
        Ok(v)
    }
}
impl App {
    pub fn setup_action(&mut self, action: Action) -> Result<()> {
        use Action::*;
        if self.store.blocked {
            return Err("Recover the native workspace first.".into());
        }
        if matches!(action, Open) {
            self.confirm_restore = false;
            self.setup = Some(if self.store.native {
                Setup::new(&self.reference.data)
            } else {
                Setup::initial()
            });
            return Ok(());
        }
        let w = self.setup.as_mut().ok_or("Setup closed")?;
        match action {
            Open => (),
            Close => {
                if !self.store.native {
                    self.store.skip()?
                }
                self.setup = None
            }
            Set(i, v) => {
                if i == 0 {
                    w.options[7] = v.clone()
                }
                w.options[i] = v
            }
            Toggle(i, b) => w.flags[i] = b,
            Back => w.step = w.step.saturating_sub(1),
            Next => {
                if w.step == 2
                    && (!w.options[5].trim().is_empty() || !w.options[6].trim().is_empty())
                {
                    w.add()?
                }
                w.step = (w.step + 1).min(3)
            }
            Add => w.add()?,
            Remove(i) => {
                if i < w.additions.len() {
                    w.additions.remove(i);
                }
            }
            Finish if w.step == 3 => {
                let next = w.apply(self.store.native.then_some(&self.reference.data))?;
                if self.store.native {
                    self.store.commit(&mut self.reference, next)?
                } else {
                    self.store.start(&mut self.reference, next)?
                }
                self.setup = None;
                self.page = 0;
                self.store.notice = "Setup complete. Manage characters in Settings.".into();
            }
            Finish => (),
        }
        Ok(())
    }
}

#[test]
fn friendly_zones_keep_canonical_ids() {
    for (id, label) in ZONES
        .into_iter()
        .chain([("America/Port_of_Spain", "America/Port of Spain")])
    {
        let v = json!({"settings":{"resetTimeZone":id}});
        let w = Setup::new(&v);
        assert_eq!(Zone(&w.options[1]).to_string(), label);
        let saved = w.apply(Some(&v)).unwrap();
        assert_eq!(saved["settings"]["timeZone"], id);
        assert_eq!(saved["settings"]["resetTimeZone"], id);
        assert_eq!(zone(&saved["settings"]).to_string(), label);
    }
}
#[test]
fn clean_profile_has_no_play_history() {
    let d = fresh();
    for field in [
        "items",
        "notes",
        "playerTests",
        "companionTests",
        "transactions",
        "characters",
        "playerBuilds",
        "achievements",
        "research",
    ] {
        assert!(d[field].as_array().unwrap().is_empty());
    }
    for c in d["companions"].as_array().unwrap() {
        assert!(c["builds"].as_array().unwrap().is_empty());
        assert_eq!(c["photo"], "");
    }
}
