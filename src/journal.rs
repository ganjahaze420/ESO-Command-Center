pub mod analysis;
pub mod insights;
type Groups = &'static [(&'static str, &'static [(&'static str, &'static str, &'static str)])];

// Keep saved metric IDs stable. The two forms own their prompts and units.
pub fn groups(comp:bool)->Groups {
    if comp {COMPANION_GROUPS} else {PLAYER_GROUPS}
}
#[test]
fn prompts_match_the_subject(){
    let keys=|comp|groups(comp).iter().flat_map(|g|g.1).map(|f|f.0).collect::<Vec<_>>();
    let p=keys(false);
    let c=keys(true);
    for k in ["selfBuffs","playerBuffs","lostAggro","emergencyHeals","commandResponse","positioning","hazardResponse"] {
        assert!(!p.contains(&k) && c.contains(&k));
    }
    for k in ["barSwaps","resourcePressure","blocksMissed","rotationBreaks","criticalRate"] {
        assert!(p.contains(&k) && !c.contains(&k));
    }
    assert!(!CONDITIONS.iter().any(|f|f.0=="assistance"));
    assert!(!COMPANION_EXTRAS.iter().any(|f|f.0=="consumables" || f.0=="playerSetupChanges"));
}
const PLAYER_GROUPS:Groups=&[
    ("Damage / DPS",&[
        ("damage","Your total damage","damage"),
        ("dps","Your sustained DPS","damage/s"),
        ("criticalRate","Your critical hit rate","%"),
        ("criticalDamage","Your critical damage","damage"),
        ("rotationBreaks","How often did you interrupt your rotation?","count"),
    ]),
    ("Healing",&[
        ("healing","Healing you provided","healing"),
        ("hps","Your healing per second","healing/s"),
        ("healingReceived","Healing you received","healing"),
        ("overhealing","Your overhealing","%"),
    ]),
    ("Tank / Survivability",&[
        ("damageTaken","Damage you took","damage"),
        ("lowestHealth","Your lowest health","%"),
        ("deaths","Your deaths","count"),
        ("survivalDuration","Time you survived","s"),
        ("defensiveUptime","Your defensive skill uptime","%"),
        ("blocksMissed","Heavy attacks you missed blocking","count"),
    ]),
    ("Support / Utility",&[
        ("buffsApplied","Buffs you maintained",""),
        ("debuffsApplied","Debuffs you applied",""),
        ("resourcesRestored","Resources you restored","resource"),
        ("supportNotes","How did you support the group?",""),
    ]),
    ("Rotation and sustain",&[
        ("barSwaps","How did bar swapping feel?",""),
        ("resourcePressure","Which resource limited your rotation?",""),
        ("heavyAttacks","Heavy attacks used for sustain","count"),
        ("rotationNotes","Which skills were difficult to maintain?",""),
    ]),
    ("Encounter",&[
        ("damageDuration","Encounter duration","s"),
        ("fluidity","How smooth was your rotation?","1–10"),
        ("reliability","How consistent was your build?","1–10"),
    ]),
];
const COMPANION_GROUPS:Groups=&[
    (
        "Damage / DPS",
        &[
            ("damage", "Damage dealt by the companion", "damage"),
            ("dps", "Companion DPS", "damage/s"),

            ("damageFocus", "Did the companion focus the intended target?", ""),
        ],
    ),
    (
        "Healing",
        &[
            ("healing", "Healing provided by the companion", "healing"),
            ("hps", "Companion healing per second", "healing/s"),
            ("healingReceived", "Healing the companion received", "healing"),
            ("overhealing", "Companion overhealing", "%"),
        ],
    ),
    (
        "Tank / Survivability",
        &[
            ("damageTaken", "Damage taken by the companion", "damage"),
            ("deaths", "Companion deaths", "count"),
            ("lowestHealth", "Lowest companion health", "%"),
            ("emergencyHeals", "Emergency heals the companion needed", "count"),
            ("lostAggro", "Times the companion lost aggro", "count"),
            ("survivalDuration", "Time the companion survived", "s"),
            ("defensiveUptime", "Companion defensive skill uptime", "%"),
        ],
    ),
    (
        "Support / Utility",
        &[
            ("selfBuffs", "Buffs the companion applied to themselves", ""),
            ("playerBuffs", "Buffs the companion applied to you", ""),
            ("buffsApplied", "Earlier buffs · recipient unspecified", ""),
            ("debuffsApplied", "Debuffs the companion applied", ""),
            ("resourcesRestored", "Resources restored by the companion", "resource"),
            ("supportNotes", "Which support skills made a difference?", ""),
        ],
    ),
    (
        "Behavior / AI",
        &[
            ("positioning", "Positioning", ""),
            ("abilityUsage", "Ability usage", ""),
            ("targeting", "Targeting", ""),
            ("movement", "Movement", ""),
            ("behaviorIssues", "Observed issues", ""),
        ],
    ),
    ("Companion tactics", &[
        ("tauntResponse","How often did the companion hold the target?",""),
        ("healResponse","Did the companion heal when needed?",""),
        ("hazardResponse","How did the companion handle area attacks?",""),
        ("commandResponse","How reliably did the companion follow commands?",""),
        ("ultimateUse","When did the companion use their ultimate?",""),
    ]),
    ("Encounter", &[
        ("damageDuration", "Encounter / kill time", "s"),
        ("fluidity", "How smoothly did the companion act?", "1–10"),
        ("reliability", "How reliably did the companion perform its role?", "1–10"),
    ]),
];
use crate::{notes::files, store::Result, App, Msg};
use iced::{
    widget::{scrollable, text_editor},
    window, Task,
};
use serde_json::{json, Value};
use std::path::PathBuf;
pub const COMPANION_EXTRAS:&[(&str,&str)]=&[
    ("encounterDetails","Enemy or boss mechanics"),
    ("startingRange","Companion starting range"),
    ("commands","Commands given to the companion"),
    ("companionEffects","Effects on the companion"),
    ("customConditions","Other companion conditions"),
];
pub const CONDITIONS: &[(&str, &str)] = &[
    ("activity", "Activity"),
    ("difficulty", "Difficulty"),
    ("party", "Were you solo or in a group?"),
    ("location", "Zone or instance"),
    ("groupSize", "Group size"),
    ("encounterDetails", "Encounter details"),
    ("playerSetupChanges", "What did you change in your build?"),
    ("buffsDebuffs", "Buffs and debuffs"),
    ("consumables", "Consumables"),
    ("environment", "Environment"),
    ("customConditions", "Other conditions"),
];
pub const CONFIG: &[(&str, &str)] = &[
    ("weaponType", "Weapon type"),
    ("weaponTrait", "Weapon trait"),
    ("weaponQuality", "Weapon quality"),
    ("weapon2", "Weapon 2 (optional)"),
    ("weapon2Trait", "Weapon 2 trait"),
    ("weapon2Quality", "Weapon 2 quality"),
    ("weaponDetails", "Earlier weapon details"),
    ("armorDetails", "Armor and jewelry"),
    ("skills", "Skills"),
    ("otherDetails", "Other details"),
];
pub fn key(comp: bool) -> &'static str {
    if comp {
        "companionTests"
    } else {
        "playerTests"
    }
}
pub fn arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v[k].as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn val(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        _ => v.to_string(),
    }
}
pub fn value(v: &Value) -> String {
    if v.is_object() {
        val(&v["value"])
    } else {
        val(v)
    }
}
pub fn find<'a>(rows: &'a [Value], id: &Value) -> Option<&'a Value> {
    rows.iter()
        .find(|r| id.as_str().is_some_and(|s| !s.is_empty()) && r["id"] == *id)
}
pub fn title(v: &Value) -> String {
    for k in ["title", "target", "date"] {
        if let Some(x) = v[k].as_str().filter(|x| !x.trim().is_empty()) {
            return x.into();
        }
    }
    "Test record".into()
}
pub fn player_id(v: &Value) -> String {
    [
        "/playerBuildId",
        "/buildId",
        "/playerBuildSnapshot/id",
        "/buildSnapshot/id",
    ]
    .iter()
    .find_map(|k| v.pointer(k)?.as_str().filter(|s| !s.is_empty()))
    .unwrap_or("")
    .into()
}
#[derive(Debug, Clone)]
pub enum Action {
    Analytics(Option<insights::Filters>),
    Timer(crate::session::Control),
    Search(String),
    New(bool),
    Open(bool, usize),
    Repeat(bool),
    Compare(Option<usize>),
    Edit,
    Back,
    Step(u8),
    Set(&'static str, &'static str, String),
    Toggle(&'static str, bool),
    Measure(&'static str, &'static str, String),
    Custom(usize, &'static str, String),
    Add,
    Remove(usize),
    Notes(text_editor::Action),
    Save,
    Delete,
    Leave(Option<usize>, Option<window::Id>),
    Cancel,
    Confirm,
    Pick,
    Picked(u128, Vec<PathBuf>),
    Inspect(usize),
    ClosePreview,
    Detach(usize),
    Caption(usize, String),
    Expand(&'static str),
}
use Action::*;
#[derive(Default)]
pub struct State {
    pub analytics: Option<insights::Filters>,
    pub planned:Option<usize>,
    pub timer:crate::session::Clock,
    pub pending_time:Option<String>,
    pub compare: Option<usize>,
    pub query: String,
    pub companion_list: bool,
    other_query: String,
    pub comp: bool,
    pub index: Option<usize>,
    pub step: u8,
    pub draft: Value,
    pub original: Value,
    pub body: text_editor::Content,
    pub ask: Option<Action>,
    pub preview: Option<(usize, files::Preview)>,
    pub expanded: Vec<&'static str>,
    pub error: String,
    session: u128,
    picking: bool,
}
fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
impl State {
    pub fn editing(&self) -> bool {
        self.step > 0
    }
    pub(crate) fn switch_list(&mut self,companion:bool){
        if self.companion_list!=companion {
            self.reset_detail();
            std::mem::swap(&mut self.query,&mut self.other_query);
            self.companion_list=companion;
        }
    }
    pub fn reset_detail(&mut self) {
        *self = Self {
            query: std::mem::take(&mut self.query),
            companion_list:self.companion_list,
            other_query:std::mem::take(&mut self.other_query),
            ..Default::default()
        }
    }
    pub(crate) fn load(&mut self, v: Value, comp: bool, index: Option<usize>, step: u8) {
        self.reset_detail();
        self.session = stamp();
        self.picking = false;
        self.comp = comp;
        self.index = index;
        self.step = step;
        self.original = v.clone();
        self.draft = v;
        let d = &mut self.draft;
        if d["notes"].is_null() {
            d["notes"] = d["observations"].clone()
        }
        self.body = text_editor::Content::with_text(d["notes"].as_str().unwrap_or(""));
        if !comp {
            d["playerBuildId"] = json!(player_id(d));
            if d["playerBuildSnapshot"].is_null() {
                d["playerBuildSnapshot"] = d["buildSnapshot"].clone()
            }
        }
        for k in ["testTypes", "customMeasurements", "attachments"] {
            if d[k].is_null() {
                d[k] = json!([])
            }
        }
        for k in ["measurements", "conditions", "customCompanionConfig"] {
            if d[k].is_null() {
                d[k] = json!({})
            }
        }
        if comp && d["measurements"].is_object() {
            for (a, b) in [
                ("damage", "damage"),
                ("damageDuration", "duration"),
                ("healing", "healing"),
                ("damageTaken", "survivability"),
                ("behaviorIssues", "behavior"),
            ] {
                if d["measurements"][a].is_null() && !val(&d[b]).is_empty() {
                    d["measurements"][a] = json!({"value":d[b]})
                }
            }
        }
    }
    fn validate(&self, stage: u8) -> Result<()> {
        let d = &self.draft;
        if self.comp && val(&d["companionId"]).is_empty() {
            return Err("Choose a companion before continuing.".into());
        }
        let date = val(&d["date"]);
        if !date.is_empty()
            && d["date"] != self.original["date"]
            && chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d").is_err()
        {
            return Err("Use a valid date in YYYY-MM-DD format.".into());
        }
        if stage >= 2 {
            for (_, fields) in groups(self.comp) {
                for &(k, label, unit) in *fields {
                    let entry = &d["measurements"][k];
                    let x = value(entry);
                    if unit.is_empty()
                        || x.is_empty()
                        || entry == &self.original["measurements"][k]
                        || (self.original["measurements"][k].is_null()
                            && entry.get("unit").is_none())
                    {
                        continue;
                    }
                    if unit == "s" {
                        if analysis::seconds(&x).is_none() {return Err(format!("Check {label}. Use seconds, M:SS or H:MM:SS."));}
                        continue;
                    }
                    if unit == "1–10" && !x.parse::<u8>().is_ok_and(|n|(1..=10).contains(&n)) {
                        return Err(format!("Use a whole number from 1 to 10 for {label}, or leave blank."));
                    }
                    if !x.parse::<f64>().is_ok_and(|n| {
                        n.is_finite()
                            && n >= 0.
                            && (unit != "%" || n <= 100.)
                            && (unit != "count" || n.fract() == 0.)
                    }) {
                        return Err(format!("Check {label}. Use a nonnegative number, whole counts and percentages up to 100."));
                    }
                }
            }
            for x in arr(d, "customMeasurements") {
                if val(&x["name"]).trim().is_empty() {
                    return Err("Name each custom measurement or remove its row.".into());
                }
            }
        }
        Ok(())
    }
    fn commit(&mut self, app: &mut App, delete: bool) -> Result<()> {
        let mut next = app.reference.data.clone();
        let k = key(self.comp);
        if next[k].is_null() {
            next[k] = json!([])
        }
        let rows = next[k].as_array_mut().ok_or("Invalid journal collection")?;
        if let Some(i) = self.index {
            if rows.get(i) != Some(&self.original) {
                return Err("Record changed. Reopen it before editing.".into());
            }
        }
        if delete {
            let i=self.index.ok_or("No saved test")?;
            let removed=rows.remove(i);
            crate::recovery::keep(&mut next,k,i,removed)?;
            app.store.commit(&mut app.reference, next)?;
            self.reset_detail();
            app.store.notice =
                crate::recovery::HELP
                    .into();
            return Ok(());
        }
        self.validate(4)?;
        let mut v = self.draft.clone();
        if self.comp {
            crate::companions::clean_pair(&mut v["customCompanionConfig"], "weaponType");
        }
        for k in ["damageDuration","survivalDuration"] {
            if v["measurements"][k] != self.original["measurements"][k] && v["measurements"][k]["unit"]=="s" {
                let raw=value(&v["measurements"][k]);
                if raw.contains(':') {
                    if let Some(n)=analysis::seconds(&raw){v["measurements"][k]["value"]=json!(n.to_string());}
                }
            }
        }
        if val(&v["id"]).is_empty() {
            v["id"] = json!(format!("test_{}", stamp()))
        }
        if val(&v["title"]).trim().is_empty() {
            let mut parts = vec![
                if self.comp {
                    val(&v["companionName"])
                } else {
                    val(&v["playerBuildSnapshot"]["name"])
                },
                val(&v["target"]),
                val(&v["date"]),
            ];
            parts.retain(|x| !x.trim().is_empty());
            v["title"] = if parts.is_empty() {
                json!("Test record")
            } else {
                json!(parts.join(" · "))
            }
        }
        if let Some(tags) = v["tags"]
            .as_array_mut()
            .filter(|_| self.draft["tags"] != self.original["tags"])
        {
            *tags = tags
                .iter()
                .filter_map(|x| x.as_str().map(str::trim))
                .filter(|x| !x.is_empty())
                .map(|x| json!(x))
                .collect()
        }
        v["updatedAt"] = json!(chrono::Utc::now().to_rfc3339());
        if self.comp {
            for (k, field) in [
                ("damage", "damage"),
                ("damageDuration", "duration"),
                ("healing", "healing"),
                ("damageTaken", "survivability"),
                ("behaviorIssues", "behavior"),
            ] {
                let x = value(&v["measurements"][k]);
                if v["measurements"][k] != self.original["measurements"][k]
                    && v["measurements"][k].get("unit").is_some()
                {
                    v[field] = if field == "behavior" || field == "survivability" {
                        json!(x)
                    } else {
                        x.parse::<f64>().map(|n| json!(n)).unwrap_or(json!(x))
                    }
                }
            }
            let original_notes = if self.original["notes"].is_null() {
                &self.original["observations"]
            } else {
                &self.original["notes"]
            };
            if self.index.is_none() || v["notes"] != *original_notes {
                v["observations"] = v["notes"].clone()
            }
        } else {
            v["buildId"] = v["playerBuildId"].clone();
            if v["buildSnapshot"].is_null()
                || v["playerBuildId"] != json!(player_id(&self.original))
            {
                v["buildSnapshot"] = v["playerBuildSnapshot"].clone()
            }
        }
        let i = if let Some(i) = self.index {
            rows[i] = v.clone();
            i
        } else {
            rows.insert(0, v.clone());
            0
        };
        if self.index.is_some(){crate::recovery::detached(&mut next,k,&self.original,&v)?;}
        if let Some(i)=self.planned {crate::session::link(&mut next,i,&v,self.comp)?;}
        app.store.commit(&mut app.reference, next)?;
        self.load(v, self.comp, Some(i), 0);
        app.store.notice = "Test saved.".into();
        Ok(())
    }
    fn save_planned_clock(&self,app:&mut App,index:usize,seconds:u64)->Result<()>{
        let mut book=crate::session::read(&app.reference.data)?;
        let p=book.active.as_mut().ok_or("Session ended")?;
        let step=p.steps.get_mut(index).ok_or("Missing encounter")?;
        if p.selected!=index || step.done || (step.kind=="Companion test")!=self.comp {
            return Err("The current activity changed. Reopen the test.".into())
        }
        p.checkpoint=None;
        if self.pending_time.is_none() || step.recorded.is_none(){step.recorded=Some(seconds)}
        app.save_book(book)?;
        app.play.fight=None;
        Ok(())
    }
    fn handle(&mut self, app: &mut App, a: Action) -> Result<Task<Msg>> {
        let data = &app.reference.data;
        let folder = app.store.path.with_file_name("journal-v1");
        let top = || {
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        };
        if let Picked(s, _) = &a {
            if *s != self.session {
                return Ok(Task::none());
            }
            self.picking = false;
            if !self.editing() || self.ask.is_some() {
                return Ok(Task::none());
            }
        }
        self.error.clear();
        if !app.store.blocked {
            app.store.notice.clear()
        }
        match a {
            Timer(control) if self.editing()=>{
                use crate::session::Control;
                let mut apply=None;
                let was_live=self.timer.running() || self.timer.paused();
                match control {
                    Control::Keep=>self.pending_time=None,
                    Control::Use=>apply=self.pending_time.take(),
                    Control::Stop if !self.timer.stopped=>{
                        self.timer.change(control);
                        let t=crate::session::time(self.timer.seconds());
                        if value(&self.draft["measurements"]["damageDuration"]).trim().is_empty(){
                            apply=Some(t);
                        }else{self.pending_time=Some(t)}
                    }
                    Control::Reset=>{self.timer.change(control);self.pending_time=None}
                    _=>self.timer.change(control)
                }
                if let Some(index)=self.planned {
                    match control {
                        Control::Start | Control::Pause if !self.timer.stopped=>{
                            app.play.fight=Some(self.timer.clone());
                            app.checkpoint_session();
                        }
                        Control::Stop if was_live || self.pending_time.is_none()=>{
                            self.save_planned_clock(app,index,self.timer.seconds())?;
                        }
                        Control::Use if apply.is_some()=>self.save_planned_clock(app,index,self.timer.seconds())?,
                        _=>{}
                    }
                }
                if let Some(t)=apply {
                    self.draft["measurements"]["damageDuration"]=json!({"value":t,"unit":"s"});
                }
            }
            Timer(_)=>{}
            Analytics(filters) => {
                if app.page == 15 && !self.editing() && self.index.is_none() {
                    self.analytics = filters;
                    return Ok(top());
                }
            }
            Search(x) => self.query = x,
            New(c) => {
                let tz = crate::setup::zone(&data["settings"])
                    .0
                    .parse::<chrono_tz::Tz>()
                    .unwrap_or(chrono_tz::UTC);
                let date = chrono::Utc::now().with_timezone(&tz).date_naive();
                self.load(json!({"title":"","date":date.to_string(),"target":"","notes":"","tags":[],"buildId":"","playerBuildId":"","attachments":[]}),c,None,1);
                return Ok(top());
            }
            Compare(index) => {
                self.compare=index;
                return Ok(top());
            }
            Repeat(current) => {
                let draft=analysis::repeat(data,&self.draft,self.comp,current)?;
                self.load(draft,self.comp,None,1);
                return Ok(top());
            }
            Open(c, i) => {
                let v = arr(data, key(c))
                    .get(i)
                    .filter(|v| v.is_object())
                    .ok_or("Record unavailable")?;
                let filters = self.analytics.take();
                self.load(v.clone(), c, Some(i), 0);
                if c { self.analytics = filters; }
                return Ok(top());
            }
            Edit => {
                self.compare=None;
                for k in ["testTypes", "customMeasurements", "attachments"] {
                    if !self.draft[k].is_array() {
                        return Err(format!("Cannot edit malformed {k}"));
                    }
                }
                for k in ["measurements", "conditions", "customCompanionConfig"] {
                    if !self.draft[k].is_object() {
                        return Err(format!("Cannot edit malformed {k}"));
                    }
                }
                self.session = stamp();
                self.picking = false;
                self.preview = None;
                self.step = 1;
                return Ok(top());
            }
            Back => {
                let filters = self.analytics.take();
                self.reset_detail();
                self.analytics = filters;
                return Ok(top());
            }
            Step(n) => {
                if n > self.step {
                    self.validate(self.step)?
                }
                self.step = n;
                self.preview = None;
                return Ok(top());
            }
            Set(group, k, x) => {
                let d = &mut self.draft;
                match k {
                    "companionId" if d[k] != x => {
                        d["companionBuildSnapshot"] = Value::Null;
                        d["buildId"] = json!("");
                        d["companionName"] = find(arr(data, "companions"), &json!(x))
                            .map(|v| v["name"].clone())
                            .unwrap_or_default()
                    }
                    "playerBuildId" if d[k] != x => {
                        d["playerBuildSnapshot"] = find(arr(data, "playerBuilds"), &json!(x))
                            .cloned()
                            .unwrap_or_default();
                        let snap = &mut d["playerBuildSnapshot"];
                        if let Some(ch) = find(arr(data, "characters"), &snap["characterId"]) {
                            snap["characterName"] = ch["name"].clone();
                            if snap["className"].is_null() {
                                snap["className"] = ch["className"].clone()
                            }
                        }
                        if !self.comp {
                            d["buildId"] = json!(x);
                            d["buildSnapshot"] = d["playerBuildSnapshot"].clone()
                        }
                    }
                    "buildId" if d[k] != x => {
                        d["companionBuildSnapshot"] =
                            find(arr(data, "companions"), &d["companionId"])
                                .and_then(|c| find(arr(c, "builds"), &json!(x)))
                                .cloned()
                                .unwrap_or_default()
                    }
                    "tags" => {
                        d[k] = json!(x.split(',').collect::<Vec<_>>());
                        return Ok(Task::none());
                    }
                    _ => {}
                }
                if group.is_empty() {
                    d[k] = json!(x)
                } else {
                    d[group][k] = json!(x)
                }
            }
            Toggle(t, on) => {
                let types = self.draft["testTypes"]
                    .as_array_mut()
                    .ok_or("Invalid types")?;
                types.retain(|x| x != t);
                if on {
                    types.push(json!(t))
                }
            }
            Measure(k, u, x) => {
                let entry = &mut self.draft["measurements"][k];
                if !entry.is_object() {
                    *entry = json!({})
                }
                entry["value"] = json!(x);
                entry["unit"] = json!(u)
            }
            Add => self.draft["customMeasurements"]
                .as_array_mut()
                .ok_or("Invalid measurements")?
                .push(json!({"name":"","unit":"","value":""})),
            Remove(i) => {
                if let Some(v) = self.draft["customMeasurements"]
                    .as_array_mut()
                    .filter(|v| i < v.len())
                {
                    v.remove(i);
                }
            }
            Custom(i, k, x) => {
                if let Some(v) = self.draft["customMeasurements"]
                    .get_mut(i)
                    .filter(|v| v.is_object())
                {
                    v[k] = json!(x)
                }
            }
            Notes(a) => {
                self.body.perform(a);
                self.draft["notes"] = json!(self.body.text().trim_end_matches('\n'))
            }
            Save => {
                if self.timer.running() || self.timer.paused() || self.pending_time.is_some(){return Err("Stop the timer and resolve the encounter time before saving.".into())}
                let planned=self.planned.is_some();
                self.commit(app, false)?;
                if planned {
                    crate::sounds::notify(&app.reference.data,crate::sounds::Cue::Task);
                    return Ok(app.navigate(Msg::Page(0)))
                }
                return Ok(top());
            }
            Delete | Leave(..) | Detach(_) => {
                self.ask = Some(a);
                return Ok(top());
            }
            Cancel => {
                self.ask = None;
                return Ok(top());
            }
            Confirm => {
                match self.ask.take() {
                    Some(Delete) => self.commit(app, true)?,
                    Some(Leave(page, id)) => {
                        if let Some(i) = self.index {
                            self.load(self.original.clone(), self.comp, Some(i), 0)
                        } else {
                            self.reset_detail()
                        }
                        if let Some(id) = id {
                            return Ok(window::close(id));
                        }
                        if let Some(i) = page {
                            return Ok(app.update(Msg::Page(i)));
                        }
                    }
                    Some(Detach(i)) => {
                        if let Some(v) = self.draft["attachments"]
                            .as_array_mut()
                            .filter(|v| i < v.len())
                        {
                            v.remove(i);
                        }
                        self.preview = None
                    }
                    _ => {}
                }
                return Ok(top());
            }
            Pick => {
                if self.picking || !self.editing() || self.ask.is_some() {
                    return Ok(Task::none());
                }
                self.picking = true;
                let session = self.session;
                return Ok(Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .add_filter("Test files", files::EXT)
                            .pick_files()
                            .await
                            .unwrap_or_default()
                            .into_iter()
                            .map(|p| p.path().to_owned())
                            .collect()
                    },
                    move |paths| Msg::Journal(Picked(session, paths)),
                ));
            }
            Picked(_, paths) => {
                for p in paths {
                    let f = files::copy_file(&folder, &p)?;
                    self.draft["attachments"]
                        .as_array_mut()
                        .ok_or("Invalid attachments")?
                        .push(f)
                }
            }
            Caption(i, x) => {
                if let Some(f) = self.draft["attachments"]
                    .get_mut(i)
                    .filter(|f| f.is_object())
                {
                    f["caption"] = json!(x.chars().take(300).collect::<String>())
                }
            }
            Inspect(i) => {
                self.preview = None;
                let a = arr(&self.draft, "attachments").get(i).ok_or("No file")?;
                self.preview = Some((
                    i,
                    files::preview(&folder, a, self.draft["id"].as_str(), "testing-journal")?,
                ));
                return Ok(top());
            }
            ClosePreview => {
                self.preview = None;
                return Ok(top());
            }
            Expand(k) => {
                if self.expanded.contains(&k) {
                    self.expanded.retain(|x| *x != k)
                } else {
                    self.expanded.push(k)
                }
            }
        }
        Ok(Task::none())
    }
}
impl App {
    pub fn journal_update(&mut self, a: Action) -> Task<Msg> {
        if !self.store.native || !matches!(self.page,8|15) {
            return Task::none();
        }
        let mut st = std::mem::take(&mut self.journal);
        let task = st.handle(self, a).unwrap_or_else(|e| {
            st.error = e;
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        });
        self.journal = st;
        task
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn fresh() -> (App, PathBuf) {
        let mut a = App::default();
        let dir = crate::test_support::temp_dir("eso-journal");
        a.setup = None;
        a.store = crate::store::Store::open(dir.join("workspace-v1.json"), &mut a.reference);
        let data = json!({"schemaVersion":1,"characters":[{"id":"char1","name":"Test Adventurer"}],"items":[],"playerTests":[],"companionTests":[],"companions":[{"id":"c","name":"Sharp-as-Night","builds":[{"id":"cb","name":"Frost tank","weapon":"Ice Staff","weaponQuality":"Legendary","armor":[{"slot":"Chest","weight":"Heavy","quality":"Superior"},{"slot":"Necklace","quality":"Fine"}],"skills":["Taunt","Shield"]}]},{"id":"d","name":"Mirri","builds":[]}],"playerBuilds":[{"id":"p","name":"Warden","characterId":"char1","armor":[{"slot":"Head","quality":"Epic"},{"slot":"Ring 1","quality":"Mythic"}],"weapons":[{"type":"Frost Staff","quality":"Normal"}]}]});
        a.store.start(&mut a.reference, data).unwrap();
        let _ = a.update(Msg::Page(8));
        (a, dir)
    }
    fn send(a: &mut App, actions: impl IntoIterator<Item = Action>) {
        for m in actions {
            let _ = a.update(Msg::Journal(m));
        }
    }
    fn set(k: &'static str, x: &str) -> Action {
        Set("", k, x.into())
    }
    fn start(a: &mut App) {
        send(
            a,
            [
                New(true),
                set("companionId", "c"),
                set("buildId", "cb"),
                set("playerBuildId", "p"),
                set("title", "Frost staff · survivability"),
                set("target", "Veteran dungeon"),
                Toggle(COMPANION_GROUPS[2].0, true),
                Step(2),
                Measure("damageTaken", "damage", "14200".into()),
                Measure("defensiveUptime", "%", "94".into()),
                Measure("survivalDuration", "s", "180".into()),
                Measure("deaths", "count", "0".into()),
                Add,
                Custom(0, "name", "Taunt uptime".into()),
                Custom(0, "unit", "%".into()),
                Custom(0, "value", "99".into()),
            ],
        )
    }
    #[test]
    fn linked_timer_continues_from_compact_into_either_journal(){
        use crate::{session::{self,Action as A,Control},pocket::Action as P};
        for comp in [false,true] {
            let (mut app,dir)=fresh();
            let _=app.update(Msg::Page(0));
            let kind=if comp{"Companion test"}else{"Player test"};
            for action in [A::Open(true),A::New(usize::MAX),A::Field("name","Timer".into()),
                A::Field("companion","c".into()),A::Field("build","cb".into()),A::Field("player","p".into()),
                A::Add(kind.into(),"First".into(),String::new()),A::Add(kind.into(),"Next".into(),String::new()),A::Save(false)]{
                let _=app.update(Msg::Session(action));
            }
            let _=app.update(Msg::Pocket(P::Enter(None,false)));
            let _=app.update(Msg::Session(A::Encounter(Control::Start)));
            let _=app.update(Msg::Pocket(P::Record));
            assert!(app.journal.timer.running(),"{}",app.store.notice);
            send(&mut app,[Timer(Control::Pause),Timer(Control::Start),Timer(Control::Stop)]);
            let plan=session::read(&app.reference.data).unwrap().active.unwrap();
            assert!(plan.steps[0].recorded.is_some() && !plan.steps[0].done);
            assert!(app.play.fight.is_none() && plan.checkpoint.is_none());
            send(&mut app,[Measure("damageDuration","s","1:02:03".into()),Save]);
            assert_eq!(app.page,0,"{}",app.journal.error);
            let reports=app.reference.rows(key(comp));
            assert_eq!(reports.len(),1);
            assert_eq!(value(&reports[0]["measurements"]["damageDuration"]),"3723");
            let _=app.update(Msg::Session(A::Test));
            assert!(!app.journal.timer.running() && !app.journal.timer.stopped);
            assert!(value(&app.journal.draft["measurements"]["damageDuration"]).is_empty());
            let _=fs::remove_dir_all(dir);
        }
    }
    #[test]
    fn stopped_compact_attempt_survives_reopen_and_reaches_recap(){
        use crate::{session::{self,Action as A,Control},pocket::Action as P};
        for comp in [true,false]{
            let (mut app,dir)=fresh();
            let _=app.update(Msg::Page(0));
            let kind=if comp{"Companion test"}else{"Player test"};
            let mut data=app.reference.data.clone();
            let mut board=crate::routines::board(&data).unwrap();
            board[4].activities[1].title="Complete a delve".into();
            data["companionDailies"]=json!(board);
            app.store.commit(&mut app.reference,data).unwrap();
            for action in [A::Open(true),A::New(usize::MAX),A::Field("name","Morning".into()),
                A::Field("character","char1".into()),A::Field("companion","c".into()),
                A::Field("build","cb".into()),A::Field("player","p".into()),
                A::Add("Custom".into(),"Writs".into(),String::new()),
                A::Add(kind.into(),"Sharpfang".into(),String::new()),
                A::Add("Companion daily".into(),"Complete a delve".into(),"4".into()),A::Save(false),A::Complete(0)]{
                let _=app.update(Msg::Session(action));
            }
            let _=app.update(Msg::Pocket(P::Enter(None,false)));
            let _=app.update(Msg::Session(A::Encounter(Control::Start)));
            assert!(app.play.fight.as_ref().unwrap().running());
            let _=app.update(Msg::Pocket(P::Full));
            let _=app.update(Msg::Session(A::Encounter(Control::Pause)));
            let mut paused=session::Clock::recorded(450);
            paused.stopped=false;
            app.play.fight=Some(paused);
            let _=app.update(Msg::Session(A::Encounter(Control::Stop)));
            app.play=Default::default();
            for action in [A::Open(true),A::Test]{let _=app.update(Msg::Session(action));}
            assert_eq!(value(&app.journal.draft["measurements"]["damageDuration"]),"7:30");
            send(&mut app,[Save]);
            assert_eq!(app.page,0,"{}",app.journal.error);
            for action in [A::Skip,A::Finish,A::Finish]{let _=app.update(Msg::Session(action));}
            let book=session::read(&app.reference.data).unwrap();
            let recap=&book.history[0];
            assert_eq!(recap.steps.iter().filter(|s|s.done).count(),2);
            assert!(recap.steps[2].skipped && !recap.steps[2].done);
            assert!(matches!(session::source(&app,&recap.steps[2]),Some((false,_))));
            let report=&app.reference.rows(key(comp))[0];
            assert_eq!(recap.steps[1].report,val(&report["id"]));
            assert_eq!(value(&report["measurements"]["damageDuration"]),"450");
            let _=fs::remove_dir_all(dir);
        }
    }
    #[test]
    fn timed_plan_returns_to_dashboard_with_a_single_saved_report(){
        use crate::session::{self,Action as A,Control};
        let (mut a,dir)=fresh();
        let _=a.update(Msg::Page(0));
        for action in [A::Open(true),A::New(0),A::Field("companion","c".into()),A::Field("build","cb".into()),
            A::Save(false),A::Encounter(Control::Start),A::Encounter(Control::Stop)] {
            let _=a.update(Msg::Session(action));
        }
        let mut b=session::read(&a.reference.data).unwrap();
        let p=b.active.as_mut().unwrap();
        assert!(p.steps[0].recorded.is_some());
        assert!(!p.steps[0].done);
        p.steps[0].recorded=Some(450);
        let mut data=a.reference.data.clone();
        data["playSessions"]=json!(b);
        a.store.commit(&mut a.reference,data).unwrap();
        let _=a.update(Msg::Session(A::Test));
        assert_eq!(value(&a.journal.draft["measurements"]["damageDuration"]),"7:30");
        assert_eq!(a.journal.draft["companionBuildSnapshot"]["name"],"Frost tank");
        send(&mut a,[Save]);
        assert_eq!(a.page,0,"{}",a.journal.error);
        let tests=a.reference.rows("companionTests");
        assert_eq!(tests.len(),1);
        assert_eq!(tests[0]["duration"],450.0);
        let plan=session::read(&a.reference.data).unwrap().active.unwrap();
        assert_eq!(plan.steps[0].report,val(&tests[0]["id"]));
        assert!(plan.steps[0].done && plan.steps[0].recorded.is_none());
        assert_eq!(plan.selected,1);
        let _=std::fs::remove_dir_all(dir);
    }
    #[test]
    fn companion_clock_follows_steps_and_buffs_keep_their_recipients() {
        use crate::session::Control;
        let (mut a,dir)=fresh();
        let _=a.update(Msg::Page(15));
        send(&mut a,[New(true),Timer(Control::Start),set("companionId","c"),
            set("target","Sharpfang"),Toggle("Support / Utility",true),Step(2),
            Measure("selfBuffs","","Sleetmail · 20% damage reduction".into()),
            Measure("playerBuffs","","Sleetmail · Major Resolve".into()),Step(3)]);
        assert!(a.journal.timer.running());
        send(&mut a,[Timer(Control::Pause),Step(2),Step(3),Timer(Control::Start),Step(4)]);
        assert_eq!(a.journal.step,4);
        assert!(a.journal.timer.running());
        send(&mut a,[Timer(Control::Stop)]);
        let recorded=a.journal.timer.seconds();
        send(&mut a,[Save]);
        let m=&a.reference.data["companionTests"][0]["measurements"];
        assert_eq!(value(&m["damageDuration"]),recorded.to_string());
        assert_eq!(value(&m["selfBuffs"]),"Sleetmail · 20% damage reduction");
        assert_eq!(value(&m["playerBuffs"]),"Sleetmail · Major Resolve");
        assert!(m.get("buffsApplied").is_none());
        let mut legacy=a.reference.data.clone();
        legacy["companionTests"][0]["measurements"]["buffsApplied"]=json!("Legacy effect");
        a.store.commit(&mut a.reference,legacy).unwrap();
        send(&mut a,[Open(true,0),Edit,Step(2),Measure("playerBuffs","","Major Resolve".into()),Step(3),Step(4),Save]);
        let m=&a.reference.data["companionTests"][0]["measurements"];
        assert_eq!(value(&m["buffsApplied"]),"Legacy effect");
        assert_eq!(value(&m["playerBuffs"]),"Major Resolve");
        let _=fs::remove_dir_all(dir);
    }
    #[test]
    fn encounter_stopwatch_preserves_manual_entry_and_resets_between_attempts() {
        use crate::session::Control;
        let (mut a,dir)=fresh();
        for comp in [false,true] {
            send(&mut a,[New(comp),Measure("damageDuration","s","45".into()),Timer(Control::Start),Timer(Control::Stop)]);
            assert!(a.journal.pending_time.is_some());
            send(&mut a,[Timer(Control::Keep)]);
            assert_eq!(value(&a.journal.draft["measurements"]["damageDuration"]),"45");
            send(&mut a,[New(comp)]);
            assert!(!a.journal.timer.stopped);
            assert!(a.journal.pending_time.is_none());
        }
        let _=std::fs::remove_dir_all(dir);
    }
    #[test]
    fn repeat_keeps_history() {
        let (mut a,dir)=fresh();
        start(&mut a);
        send(&mut a,[Set("conditions","difficulty","Veteran".into()),Measure("damageDuration","s","7:30".into()),Save]);
        let saved=a.reference.data["companionTests"][0].clone();
        assert_eq!(saved["measurements"]["damageDuration"]["value"],"450");
        send(&mut a,[Repeat(false)]);
        assert_eq!(a.journal.draft["conditions"],saved["conditions"]);
        assert_eq!(a.journal.draft["companionBuildSnapshot"],saved["companionBuildSnapshot"]);
        assert_eq!(a.journal.draft["customMeasurements"][0]["value"],"");
        assert_eq!(a.journal.draft["measurements"],json!({}));
        send(&mut a,[Measure("fluidity","1–10","11".into()),Save]);
        assert!(!a.journal.error.is_empty());
        send(&mut a,[Measure("fluidity","1–10","9".into()),Save]);
        assert_eq!(a.reference.data["companionTests"][1],saved);
        assert_ne!(a.reference.data["companionTests"][0]["id"],saved["id"]);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn snapshot_and_legacy() {
        let (mut a, dir) = fresh();
        start(&mut a);
        send(
            &mut a,
            [
                Step(3),
                Set("conditions", "difficulty", "Veteran".into()),
                Set("customCompanionConfig", "weaponType", "Sword".into()),
                Set("customCompanionConfig", "weapon2", "Shield".into()),
                Set("customCompanionConfig", "weapon2Trait", "Bolstered".into()),
                Set(
                    "customCompanionConfig",
                    "weapon2Quality",
                    "Legendary".into(),
                ),
                Step(4),
                Save,
            ],
        );
        assert_eq!(a.journal.step, 0);
        let old = a.reference.data["companionTests"][0].clone();
        assert_eq!(old["companionBuildSnapshot"]["weapon"], "Ice Staff");
        assert_eq!(old["customCompanionConfig"]["weapon2"], "Shield");
        assert_eq!(old["customCompanionConfig"]["weapon2Quality"], "Legendary");
        assert_eq!(old["customCompanionConfig"]["weapon2Trait"], "Bolstered");
        assert_eq!(old["survivability"], "14200");
        assert_eq!(old["customMeasurements"][0]["unit"], "%");
        let mut v = a.reference.data.clone();
        v["companions"][0]["builds"][0]["weapon"] = json!("Bow");
        v["companionTests"][0]["legacy"] = json!("Keep me");
        v["companionTests"][0]["damage"] = json!(999);
        v["companionTests"][0]["notes"] = Value::Null;
        v["companionTests"][0]["observations"] = json!("Original");
        a.store.commit(&mut a.reference, v).unwrap();
        send(
            &mut a,
            [
                Back,
                Open(true, 0),
                Edit,
                set("title", "Edited"),
                Step(2),
                Step(3),
                Step(4),
                Save,
            ],
        );
        let t = &a.reference.data["companionTests"][0];
        assert_eq!(t["legacy"], "Keep me");
        assert_eq!(t["notes"], "Original");
        assert_eq!(t["id"], old["id"]);
        assert_eq!(t["companionBuildSnapshot"], old["companionBuildSnapshot"]);
        assert_eq!(t["measurements"]["damage"]["value"], 999);
        send(&mut a, [Edit, set("companionId", "d")]);
        assert_eq!(a.journal.draft["buildId"], "");
        assert!(a.journal.draft["companionBuildSnapshot"].is_null());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn player_files_and_delete() {
        let (mut a, dir) = fresh();
        let p = dir.join("damage.log");
        fs::write(&p, "damage 200").unwrap();
        let img = dir.join("trial.png");
        fs::write(&img, crate::ICON).unwrap();
        send(
            &mut a,
            [
                New(false),
                set("playerBuildId", "p"),
                Toggle(PLAYER_GROUPS[0].0, true),
                Step(2),
                Measure("dps", "damage/s", "200".into()),
                Step(3),
            ],
        );
        let session = a.journal.session;
        send(
            &mut a,
            [Pick, Pick, Picked(session.wrapping_sub(1), vec![])],
        );
        assert!(a.journal.picking);
        send(&mut a, [Picked(session, vec![])]);
        assert!(!a.journal.picking);
        send(&mut a, [Pick]);
        send(
            &mut a,
            [
                Picked(session, vec![p, img]),
                Caption(0, "Parse".into()),
                Step(4),
                Save,
                Back,
                Open(false, 0),
                Inspect(0),
            ],
        );
        assert!(matches!(&a.journal.preview,Some((0,files::Preview::Text(x)))if x=="damage 200"));
        send(&mut a, [ClosePreview, Inspect(1)]);
        assert!(matches!(
            a.journal.preview,
            Some((1, files::Preview::Image(_)))
        ));
        let t = &a.reference.data["playerTests"][0];
        assert_eq!(t["attachments"][0]["caption"], "Parse");
        assert_eq!(t["buildSnapshot"]["id"], "p");
        assert!(crate::player::linked(t, true, "p"));
        send(
            &mut a,
            [
                ClosePreview,
                Edit,
                Step(3),
                Detach(0),
                Cancel,
                Detach(1),
                Confirm,
                Step(4),
                Save,
                Delete,
                Cancel,
            ],
        );
        assert_eq!(
            arr(&a.reference.data["playerTests"][0], "attachments").len(),
            1
        );
        send(&mut a, [Delete, Confirm]);
        assert!(a.reference.rows("playerTests").is_empty());
        assert_eq!(a.reference.rows("playerBuilds").len(), 1);
        a.store.restore(&mut a.reference).unwrap();
        assert_eq!(a.reference.rows("playerTests").len(), 1);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn validation_and_discard() {
        let (mut a, dir) = fresh();
        send(&mut a, [New(true), Step(2)]);
        assert_eq!(a.journal.step, 1);
        assert!(!a.journal.error.is_empty());
        send(
            &mut a,
            [set("companionId", "c"), set("date", "2026-02-30"), Step(2)],
        );
        assert_eq!(a.journal.step, 1);
        send(
            &mut a,
            [
                set("date", "2026-12-18"),
                Step(2),
                Measure("overhealing", "%", "101".into()),
                Step(3),
            ],
        );
        assert_eq!(a.journal.step, 2);
        let _ = a.update(Msg::Page(0));
        assert_eq!(a.page, 8);
        send(&mut a, [Cancel]);
        assert_eq!(a.journal.step, 2);
        let _ = a.update(Msg::Page(0));
        send(&mut a, [Confirm]);
        assert_eq!(a.page, 0);
        assert!(a.reference.rows("companionTests").is_empty());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn stale_write() {
        let (mut a, dir) = fresh();
        send(&mut a, [New(false), set("title", "Draft"), Step(4)]);
        let mut external = a.reference.data.clone();
        external["another"] = json!(1);
        fs::write(&a.store.path, external.to_string()).unwrap();
        send(&mut a, [Save]);
        assert!(a.journal.editing());
        assert_eq!(a.journal.draft["title"], "Draft");
        assert!(!a.journal.error.is_empty());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn journal_screens() {
        use iced::{Pixels, Rectangle, Renderer, Size};
        let (mut app, dir) = fresh();
        let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
            crate::typography::test_font(),
            Pixels(16.),
        ));
        start(&mut app);
        for (screen, actions) in [
            ("measurements", vec![]),
            ("conditions", vec![Step(3)]),
            ("review", vec![Step(4), Expand("playerBuildSnapshot")]),
            (
                "detail",
                vec![
                    Save,
                    Expand("playerBuildSnapshot"),
                    Expand("companionBuildSnapshot"),
                ],
            ),
            ("comparison", vec![Repeat(true),Measure("damageTaken","damage","13000".into()),Save,Compare(Some(1))]),
            ("list", vec![Back]),
            ("create", vec![New(false)]),
        ] {
            send(&mut app, actions);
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
                        pm.save_png(format!("journal-{screen}-{w}.png")).unwrap()
                    }
                }
            }
        }
        fs::remove_dir_all(dir).unwrap()
    }
}
