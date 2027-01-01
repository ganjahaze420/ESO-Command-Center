use crate::{store::Result, App, Msg};
use base64::{engine::general_purpose::STANDARD, Engine};
use iced::{
    widget::{image::Handle, scrollable},
    Task,
};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
};
pub mod banner;
pub const SLOTS: [&str; 10] = [
    "Head",
    "Shoulders",
    "Chest",
    "Hands",
    "Waist",
    "Legs",
    "Feet",
    "Necklace",
    "Ring 1",
    "Ring 2",
];
pub const ROLES: [&str; 6] = [
    "Tank",
    "Healer",
    "DPS",
    "Support DPS",
    "Support Healer",
    "Hybrid",
];
pub const QUALITIES: [&str; 5] = ["Normal", "Fine", "Superior", "Epic", "Legendary"];
pub const TRAITS: [&str; 9] = [
    "Aggressive",
    "Augmented",
    "Bolstered",
    "Focused",
    "Prolific",
    "Quickened",
    "Shattering",
    "Soothing",
    "Vigorous",
];
// Blackwood Update 30 trait names. Preserve unknown custom labels verbatim.
pub fn trait_label(raw: &str) -> &str {
    let key = raw.trim().to_ascii_lowercase();
    match key.as_str() {
        "agressive" | "aggresive" => "Aggressive",
        "bolsterd" | "bolstred" => "Bolstered",
        "focussed" => "Focused",
        "prolfic" | "proliffic" => "Prolific",
        "quickend" | "quickenned" => "Quickened",
        "shatering" => "Shattering",
        "soothng" => "Soothing",
        "vigourous" | "vigorus" | "vigerous" => "Vigorous",
        _ => TRAITS.iter().copied().find(|t| t.eq_ignore_ascii_case(&key)).unwrap_or(raw),
    }
}

pub fn trait_summary(b: &Value) -> String {
    let mut counts = std::collections::BTreeMap::new();
    let mut count = |s: &str| {
        if !s.trim().is_empty() {
            *counts.entry(trait_label(s).to_string()).or_insert(0usize) += 1;
        }
    };
    count(val(b,"weaponTrait"));
    if ONE_HAND.contains(&val(b,"weapon")) && ONE_HAND.contains(&val(b,"weapon2")) {
        count(val(b,"weapon2Trait"));
    }
    for item in rows(b,"armor").iter().take(10) { count(val(item,"trait")); }
    counts.into_iter().map(|(name, n)| format!("{name} ×{n}")).collect::<Vec<_>>().join("   ·   ")
}

#[test]
fn trait_slots() {
    for label in TRAITS {
        let item = json!({"trait":label.to_lowercase()});
        let build = json!({"weapon":"Sword","weapon2":"Shield","weaponTrait":label,
            "weapon2Trait":label,"armor":vec![item;10]});
        assert_eq!(trait_summary(&build),format!("{label} ×12"));
    }
    assert_eq!(trait_label(" Vigourous "), "Vigorous");
    assert_eq!(trait_label("Custom"),"Custom");
}

pub const ONE_HAND: [&str; 5] = ["Axe", "Dagger", "Mace", "Sword", "Shield"];
pub fn pair(b: &Value) -> String {
    let first = val(b, "weapon");
    let second = val(b, "weapon2");
    if ONE_HAND.contains(&first) && ONE_HAND.contains(&second) {
        format!("{first} + {second}")
    } else {
        first.to_owned()
    }
}
pub fn current_weapon(c: &Value) -> String {
    let b = active(c);
    if b.is_null() {
        val(c, "weapon").to_owned()
    } else {
        pair(b)
    }
}
pub fn clean_pair(b: &mut Value, key: &str) {
    if !ONE_HAND.contains(&val(b, key)) || !ONE_HAND.contains(&val(b, "weapon2")) {
        if let Some(m) = b.as_object_mut() {
            for k in ["weapon2", "weapon2Trait", "weapon2Quality"] {
                m.remove(k);
            }
        }
    }
}
#[test]
fn weapon_tracks_active() {
    let mut c = json!({"weapon":"Bow","activeBuildId":"a","builds":[{"id":"a","weapon":"Sword","weapon2":"Shield"},{"id":"b","weapon":"Ice Staff"}]});
    assert_eq!(current_weapon(&c), "Sword + Shield");
    c["activeBuildId"] = json!("b");
    assert_eq!(current_weapon(&c), "Ice Staff");
    c["activeBuildId"] = json!("");
    assert_eq!(current_weapon(&c), "Bow");
    clean_pair(&mut c["builds"][1], "weapon");
    assert!(c["builds"][1].get("weapon2").is_none());
}
pub const WEAPONS: [&str; 13] = [
    "Axe",
    "Battle Axe",
    "Bow",
    "Dagger",
    "Greatsword",
    "Ice Staff",
    "Inferno Staff",
    "Lightning Staff",
    "Mace",
    "Maul",
    "Restoration Staff",
    "Shield",
    "Sword",
];
pub const SORT: [&str; 5] = ["Manual", "Name", "Favorites", "Role", "Most builds"];
pub const FILTER: [&str; 4] = ["All builds", "Has builds", "No builds", "Active build"];
pub fn val<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
pub fn rows<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v[k].as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn active(c: &Value) -> &Value {
    rows(c, "builds")
        .iter()
        .find(|b| !val(b, "id").is_empty() && b["id"] == c["activeBuildId"])
        .unwrap_or(&Value::Null)
}
pub fn role(c: &Value) -> &str {
    let a = val(active(c), "role");
    if a.is_empty() {
        val(c, "role")
    } else {
        a
    }
}
pub fn linked(t: &Value, c: &Value, b: Option<&Value>) -> bool {
    t["companionId"] == c["id"] && b.is_none_or(|b| t["buildId"] == b["id"])
}
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Screen {
    #[default]
    Roster,
    Profile,
    Identity,
    Build,
    Compare,
    Delete,
}
#[derive(Debug, Clone)]
pub enum Action {
    Roster,
    Open(usize),
    Favorite(usize),
    Move(usize, usize),
    Shift(usize, usize),
    Filter(usize, String),
    Favorites(bool),
    Identity(bool),
    Build(Option<usize>),
    Field(String, String),
    Portrait,
    ClearPhoto,
    Feature(String),
    ChooseBanner,
    ClearBanner,
    CropBanner(usize, u16),
    Save,
    Cancel,
    Activate(usize),
    Duplicate(usize),
    Ask(Option<usize>),
    Confirm,
    Compare(Option<usize>),
    Pick(usize, usize),
    History(usize),
}
#[derive(Default)]
pub struct State {
    pub screen: Screen,
    pub index: usize,
    pub build: Option<usize>,
    pub draft: Value,
    pub adding: bool,
    pub filters: [String; 5],
    pub favorites: bool,
    pub pair: [usize; 2],
    pub from_profile: bool,
    pub expanded: Option<usize>,
    pub photos: HashMap<String, Handle>,
    pub preview: Option<Handle>,
    pub banners: banner::Cache,
    pub featured: String,
}
impl State {
    pub fn load(v: &Value) -> Self {
        let mut state = State::default();
        for c in rows(v, "companions") {
            if let Some(handle) = portrait(val(c, "photo")) {
                state.photos.insert(val(c, "id").into(), handle);
            }
        }
        state
    }
    pub fn filtered(&self, v: &Value) -> Vec<usize> {
        let cs = rows(v, "companions");
        let [query, filter, mode, sort, keepsake] = &self.filters;
        let q = query.trim().to_lowercase();
        let mut list = cs
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                (!self.favorites || c["favorite"] == true)
                    && (keepsake.is_empty()
                        || keepsake == "All keepsakes"
                        || if keepsake == "Unset" {
                            val(c, "keepsake").is_empty()
                        } else {
                            val(c, "keepsake").eq_ignore_ascii_case(keepsake)
                        })
                    && (filter.is_empty()
                        || filter == "All roles"
                        || role(c) == filter
                        || val(c, "role") == filter)
                    && (match mode.as_str() {
                        "Has builds" => !rows(c, "builds").is_empty(),
                        "No builds" => rows(c, "builds").is_empty(),
                        "Active build" => !active(c).is_null(),
                        _ => true,
                    })
                    && (q.is_empty()
                        || [
                            val(c, "name"),
                            val(c, "className"),
                            role(c),
                            val(c, "weapon"),
                            val(active(c), "weapon"),
                        ]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&q))
                        || rows(c, "builds")
                            .iter()
                            .any(|b| val(b, "name").to_lowercase().contains(&q)))
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        match sort.as_str() {
            "Name" => list.sort_by_key(|i| val(&cs[*i], "name").to_lowercase()),
            "Role" => list.sort_by_key(|i| role(&cs[*i])),
            "Favorites" => list.sort_by_key(|i| cs[*i]["favorite"] != true),
            "Most builds" => list.sort_by_key(|i| std::cmp::Reverse(rows(&cs[*i], "builds").len())),
            _ => (),
        }
        list
    }
}
pub fn choices(v: &Value) -> Vec<(usize, usize)> {
    rows(v, "companions")
        .iter()
        .enumerate()
        .flat_map(|(i, c)| (0..rows(c, "builds").len()).map(move |j| (i, j)))
        .collect()
}
pub(crate) fn decode(bytes: &[u8]) -> Result<image::DynamicImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 << 20);
    reader.limits(limits);
    reader
        .decode()
        .map_err(|e| format!("Cannot load portrait ({e})"))
}
fn portrait(src: &str) -> Option<Handle> {
    if src.len() > 1_400_000 {
        return None;
    }
    let bytes = STANDARD.decode(src.split_once(";base64,")?.1).ok()?;
    let im = decode(&bytes).ok()?.thumbnail(256, 256).into_rgba8();
    Some(Handle::from_rgba(im.width(), im.height(), im.into_raw()))
}
fn photo_bytes(bytes: &[u8]) -> Result<String> {
    if bytes.len() > 25 << 20 {
        return Err("Choose an image under 25 MiB.".into());
    }
    let im = decode(bytes)?;
    let side = im.width().min(im.height());
    let face = im
        .crop_imm(
            (im.width() - side) / 2,
            (im.height() - side) / 4,
            side,
            side,
        )
        .thumbnail(384, 384);
    let mut buf = Cursor::new(Vec::new());
    face.write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(buf.into_inner())
    ))
}
fn uid(prefix: &str) -> String {
    format!(
        "{prefix}_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}
fn check_ids(items: &[Value]) -> Result<()> {
    let mut ids = HashSet::new();
    for v in items {
        let id = val(v, "id");
        if id.trim().is_empty() || !ids.insert(id) {
            return Err(
                "Missing or duplicate record ID. Changes blocked to protect linked tests.".into(),
            );
        }
    }
    Ok(())
}
fn prepare(b: &mut Value) -> Result<()> {
    for key in ["weaponTrait","weapon2Trait"] {
        if let Some(v) = b[key].as_str() { b[key] = json!(trait_label(v)); }
    }
    for (key, n) in [("armor", 10), ("skills", 6)] {
        if b[key].is_null() {
            b[key] = json!([])
        }
        let arr = b[key]
            .as_array_mut()
            .ok_or(format!("Invalid {key} list."))?;
        while arr.len() < n {
            arr.push(Value::Null)
        }
        for (i, a) in arr.iter_mut().take(n).enumerate() {
            if key == "armor" {
                if a.is_null() {
                    *a = json!({})
                }
                if !a.is_object() {
                    return Err("Invalid equipment entry.".into());
                }
                if val(a, "slot").is_empty() {
                    a["slot"] = json!(SLOTS[i])
                }
                if let Some(v) = a["trait"].as_str() { a["trait"] = json!(trait_label(v)); }
                for k in ["weight", "trait", "quality"] {
                    if a[k].is_null() {
                        a[k] = json!("")
                    }
                }
            } else if a.is_null() {
                *a = json!("")
            }
        }
    }
    Ok(())
}
fn field(d: &mut Value, k: &str, s: String) -> Result<()> {
    if k.starts_with('/') {
        *d.pointer_mut(k).ok_or("Missing field")? = json!(s)
    } else {
        d[k] = json!(s)
    }
    Ok(())
}
impl App {
    pub fn companion_update(&mut self, a: Action) -> Task<Msg> {
        use Action::*;
        let top = !matches!(
            a,
            Field(..)
                | Filter(..)
                | Favorites(_)
                | Favorite(_)
                | Move(..)
                | Shift(..)
                | Portrait
                | ClearPhoto
                | Feature(_)
                | ChooseBanner
                | ClearBanner
                | CropBanner(..)
                | History(_)
                | Pick(..)
        );
        self.store.notice.clear();
        if let Err(e) = self.change_companion(a) {
            self.store.notice = e
        }
        if top || !self.store.notice.is_empty() {
            scrollable::snap_to(
                scrollable::Id::new("main"),
                scrollable::RelativeOffset::START,
            )
        } else {
            Task::none()
        }
    }
    fn change_companion(&mut self, a: Action) -> Result<()> {
        use Action::*;
        if !self.store.native {
            return Err("Create a native workspace first.".into());
        }
        let st = &mut self.companions;
        let data = &self.reference.data;
        let cs = rows(data, "companions");
        let c = &data["companions"][st.index];
        match a {
            Feature(id) => {
                st.featured = id;
                return Ok(());
            }
            Roster => {
                st.screen = Screen::Roster;
                st.draft = Value::Null;
                return Ok(());
            }
            Open(i) if i < cs.len() => {
                st.index = i;
                st.screen = Screen::Profile;
                st.expanded = None;
                return Ok(());
            }
            Filter(k, v) => {
                st.filters[k] = v;
                return Ok(());
            }
            Favorites(v) => {
                st.favorites = v;
                return Ok(());
            }
            History(i) => {
                st.expanded = if st.expanded == Some(i) {
                    None
                } else {
                    Some(i)
                };
                return Ok(());
            }
            Cancel => {
                st.banners = Default::default();
                st.screen = if (st.screen == Screen::Identity && st.adding)
                    || (st.screen == Screen::Compare && !st.from_profile)
                {
                    Screen::Roster
                } else {
                    Screen::Profile
                };
                st.draft = Value::Null;
                st.preview = None;
                return Ok(());
            }
            Compare(j) => {
                let pairs = choices(data);
                if pairs.len() < 2 {
                    return Err("Save two builds to compare them.".into());
                }
                st.from_profile = st.screen == Screen::Profile;
                let first = j
                    .and_then(|j| pairs.iter().position(|p| *p == (st.index, j)))
                    .unwrap_or(0);
                st.pair = [first, if first == 0 { 1 } else { 0 }];
                st.screen = Screen::Compare;
                return Ok(());
            }
            Pick(side, i) => {
                if st.pair[1 - side] == i {
                    st.pair.swap(0, 1)
                } else {
                    st.pair[side] = i
                }
                return Ok(());
            }
            _ => (),
        }
        check_ids(cs)?;
        if !c.is_null() {
            check_ids(rows(c, "builds"))?
        }
        match a {
            Identity(new) => {
                st.adding = new;
                st.draft = if new {
                    json!({"id":uid("comp"),"builds":[],"favorite":false,"activeBuildId":""})
                } else {
                    c.clone()
                };
                st.preview = portrait(val(&st.draft, "photo"));
                st.screen = Screen::Identity;
                return Ok(());
            }
            Build(j) => {
                if !c["builds"].is_null() && !c["builds"].is_array() {
                    return Err("Cannot edit an invalid build list.".into());
                }
                let mut d = if let Some(j) = j {
                    rows(c, "builds").get(j).ok_or("Missing build")?.clone()
                } else {
                    json!({"id":uid("build"),"status":"Experimental"})
                };
                prepare(&mut d)?;
                st.draft = d;
                st.build = j;
                st.screen = Screen::Build;
                return Ok(());
            }
            Field(k, v) => return field(&mut st.draft, &k, v),
            CropBanner(i, value) if st.screen == Screen::Identity => {
                if let Some(&key) = banner::CROP.get(i) {
                    st.draft[key] = json!(value);
                }
                return Ok(());
            }
            ChooseBanner | ClearBanner if st.screen == Screen::Identity => {
                let object = st.draft.as_object_mut().ok_or("Missing companion.")?;
                if matches!(a, ChooseBanner) {
                    let Some(path) = rfd::FileDialog::new()
                        .add_filter("Banner", &["png", "jpg", "jpeg", "webp"])
                        .pick_file() else { return Ok(()) };
                    let bytes = crate::data::bounded(&path, 25 << 20).map_err(|e| e.to_string())?;
                    object.insert("bannerJpeg".into(), json!(banner::import(&bytes)?));
                    object.insert("bannerMode".into(), json!("Custom"));
                } else {
                    object.remove("bannerJpeg");
                    object.remove("bannerMode");
                }
                for key in banner::CROP { object.remove(key); }
                st.banners = Default::default();
                return Ok(());
            }
            Portrait | ClearPhoto => {
                let value = if matches!(a, Portrait) {
                    let Some(p) = rfd::FileDialog::new()
                        .add_filter("Portrait", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                    else {
                        return Ok(());
                    };
                    let buf = crate::data::bounded(&p, 25 << 20).map_err(|e| e.to_string())?;
                    photo_bytes(&buf)?
                } else {
                    String::new()
                };
                st.preview = portrait(&value);
                st.draft["photo"] = json!(value);
                return Ok(());
            }
            Ask(j) => {
                st.build = j;
                st.screen = Screen::Delete;
                return Ok(());
            }
            _ => (),
        }
        let mut next = data.clone();
        if next["companions"].is_null() {
            next["companions"] = json!([])
        }
        let roster = next["companions"].as_array_mut().ok_or("Invalid roster.")?;
        let mut screen = st.screen;
        let mut index = st.index;
        let stamp = || json!(chrono::Utc::now().to_rfc3339());
        let message = match a {
            Favorite(i) => {
                roster[i]["favorite"] = json!(cs[i]["favorite"] != true);
                ""
            }
            Move(i, j) if i < cs.len() && j < cs.len() => {
                let moved = roster.remove(i);
                roster.insert(j, moved);
                ""
            }
            Save => {
                let mut d = st.draft.clone();
                let name = val(&d, "name").trim().to_string();
                if name.is_empty() {
                    return Err("Enter a name before saving.".into());
                }
                d["name"] = json!(name);
                match st.screen {
                    Screen::Identity => {
                        if st.adding {
                            index = roster.len();
                            roster.push(d)
                        } else {
                            roster[index] = d
                        }
                    }
                    Screen::Build => {
                        clean_pair(&mut d, "weapon");
                        d["updatedAt"] = stamp();
                        let target = &mut roster[index];
                        if target["builds"].is_null() {
                            target["builds"] = json!([])
                        }
                        if active(target).is_null() {
                            target["activeBuildId"] = d["id"].clone()
                        }
                        let builds = target["builds"].as_array_mut().ok_or("Invalid builds.")?;
                        if let Some(j) = st.build {
                            builds[j] = d
                        } else {
                            builds.push(d)
                        }
                    }
                    _ => return Err("No editor open.".into()),
                }
                screen = Screen::Profile;
                "Saved in the native workspace."
            }
            Shift(i, j) => {
                let list = roster[index]["builds"]
                    .as_array_mut()
                    .ok_or("Missing builds")?;
                if i >= list.len() || j >= list.len() {
                    return Err("Invalid position".into());
                }
                list.swap(i, j);
                st.expanded = Some(j);
                ""
            }
            Activate(j) => {
                roster[index]["activeBuildId"] = c["builds"][j]["id"].clone();
                "Active build updated."
            }
            Duplicate(j) => {
                let mut copy = c["builds"][j].clone();
                copy["id"] = json!(uid("build"));
                copy["name"] = json!(format!("{} (Copy)", val(&copy, "name")));
                copy["status"] = json!("Experimental");
                copy["updatedAt"] = stamp();
                roster[index]["builds"]
                    .as_array_mut()
                    .ok_or("Invalid builds.")?
                    .push(copy);
                "Experimental copy created."
            }
            Confirm if st.screen == Screen::Delete => {
                let b = st.build.map(|j| &c["builds"][j]);
                if let Some(j) = st.build {
                    let target = &mut roster[index];
                    target["builds"]
                        .as_array_mut()
                        .ok_or("Missing builds")?
                        .remove(j);
                    if active(target).is_null() {
                        target["activeBuildId"] = json!(val(&target["builds"][0], "id"))
                    }
                    screen = Screen::Profile;
                } else {
                    roster.remove(index);
                    index = 0;
                    screen = Screen::Roster;
                    let first = roster
                        .first()
                        .map(|r| val(r, "id"))
                        .unwrap_or("")
                        .to_owned();
                    if next["activeCompanionId"] == c["id"] {
                        next["activeCompanionId"] = json!(first)
                    }
                }
                if let Some(tests) = next["companionTests"].as_array_mut() {
                    tests.retain(|t| !linked(t, c, b))
                }
                if let Some(j)=st.build{
                    crate::recovery::group(data,&mut next,"companionBuild",val(c,"id"),j)?;
                }else{
                    crate::recovery::group(data,&mut next,"companions",val(c,"id"),st.index)?;
                }
                crate::recovery::HELP
            }
            _ => return Err("Action unavailable.".into()),
        };
        if matches!(a,Save) && st.screen==Screen::Build {
            if let Some(j)=st.build {
                let new=next["companions"][index]["builds"][j].clone();
                crate::versions::remember(&mut next,val(c,"id"),&c["builds"][j],&new)?;
            }
        }
        crate::versions::forget_removed(&mut next);
        check_ids(rows(&next, "companions"))?;
        for item in rows(&next, "companions") {
            check_ids(rows(item, "builds"))?
        }
        self.store.commit(&mut self.reference, next)?;
        if matches!(a, Save | Confirm) {
            st.photos = State::load(&self.reference.data).photos;
            st.draft = Value::Null;
            st.preview = None;
            st.expanded = None
        }
        st.index = index;
        st.screen = screen;
        self.store.notice = message.into();
        Ok(())
    }
}
#[test]
fn portrait_and_legacy_fields() {
    assert!(photo_bytes(b"invalid").is_err());
    let src = photo_bytes(crate::ICON).unwrap();
    assert!(portrait(&src).is_some());
    let mut b =
        json!({"weapon":"Frost Staff","armor":[{"trait":"Custom trait"}],"custom":{"version":2}});
    prepare(&mut b).unwrap();
    assert_eq!(b["armor"][0]["trait"], "Custom trait");
    assert_eq!(b["weapon"], "Frost Staff");
    assert_eq!(b["custom"]["version"], 2);
}
#[test]
fn keepsake_filter_combines_with_favorites() {
    let d = json!({"companions":[{"keepsake":"Locked"},{"keepsake":"In progress"},{"keepsake":"Unlocked","favorite":true},{}]});
    let mut s = State::default();
    for (i, label) in ["Locked", "In progress", "Unlocked", "Unset"]
        .into_iter()
        .enumerate()
    {
        s.filters[4] = label.into();
        assert_eq!(s.filtered(&d), vec![i]);
    }
    s.favorites = true;
    assert!(s.filtered(&d).is_empty());
    s.filters[4] = "All keepsakes".into();
    assert_eq!(s.filtered(&d), vec![2]);
}
