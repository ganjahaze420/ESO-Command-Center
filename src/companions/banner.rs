//! Offline artwork. Keep only the last viewed source and its current crop in memory.
use super::{active, decode, val, Handle, Result, Value, Engine, STANDARD};
use std::cell::RefCell;
use image::{DynamicImage, GenericImageView};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Art { Ice, Restoration, Shield, Fire, Lightning, TwoHanded, Dual, Bow }

const OPTIONS: [(Art, &str); 8] = [
    (Art::Ice, "Fixed · Ice staff"),
    (Art::Restoration, "Fixed · Restoration staff"),
    (Art::Shield, "Fixed · Sword and shield"),
    (Art::Fire, "Fixed · Inferno staff"),
    (Art::Lightning, "Fixed · Lightning staff"),
    (Art::TwoHanded, "Fixed · Two-handed"),
    (Art::Dual, "Fixed · Dual wield"),
    (Art::Bow, "Fixed · Bow"),
];

pub fn fixed_modes() -> impl Iterator<Item = &'static str> {
    OPTIONS.into_iter().map(|(_, name)| name)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Companion { Bastian, Mirri, Isobel, Sharp, Azandar, Tanlorin, Ember, Zerith }

fn companion(c: &Value) -> Option<Companion> {
    match val(c, "id") {
        "comp_bastian" => Some(Companion::Bastian),
        "comp_mirri" => Some(Companion::Mirri),
        "comp_isobel" => Some(Companion::Isobel),
        "comp_sharp" => Some(Companion::Sharp),
        "comp_azandar" => Some(Companion::Azandar),
        "comp_tanlorin" => Some(Companion::Tanlorin),
        "comp_ember" => Some(Companion::Ember),
        "comp_zerith" => Some(Companion::Zerith),
        _ => match val(c, "name").trim().to_ascii_lowercase().as_str() {
            "bastian hallix" => Some(Companion::Bastian),
            "mirri elendis" => Some(Companion::Mirri),
            "isobel veloise" => Some(Companion::Isobel),
            "sharp-as-night" => Some(Companion::Sharp),
            "azandar al-cybiades" => Some(Companion::Azandar),
            "tanlorin" => Some(Companion::Tanlorin),
            "ember" => Some(Companion::Ember),
            "zerith-var" => Some(Companion::Zerith),
            _ => None,
        }
    }
}

/// Cache small circular portraits separately so the featured art cache stays hot.
pub fn portrait(c: &Value) -> Option<Handle> {
    thread_local! {
        static FACES: RefCell<std::collections::HashMap<&'static str,Handle>> = RefCell::new(std::collections::HashMap::new());
    }
    let who=companion(c)?;
    let (key,bytes)=asset(who,Art::Ice);
    FACES.with(|faces| {
        if let Some(handle)=faces.borrow().get(key) {return Some(handle.clone());}
        let source=image::load_from_memory(bytes).ok()?;
        let (w,h)=source.dimensions();
        let size=h*58/100;
        let x=(w*74/100).saturating_sub(size/2).min(w.saturating_sub(size));
        let mut face=source.crop_imm(x,0,size,size)
            .resize_exact(144,144,image::imageops::FilterType::Triangle).to_rgba8();
        for (x,y,pixel) in face.enumerate_pixels_mut() {
            let r=(x as f32-71.5).hypot(y as f32-71.5);
            pixel[3]=(255. * (72.-r).clamp(0.,1.)) as u8;
        }
        let handle=Handle::from_rgba(144,144,face.into_raw());
        faces.borrow_mut().insert(key,handle.clone());
        Some(handle)
    })
}

pub fn has_art(c: &Value) -> bool { companion(c).is_some() }

// Use each asset's unique path as its cache key, including the companion.
fn asset(who: Companion, art: Art) -> (&'static str, &'static [u8]) {
    macro_rules! collection {
        ($name:literal) => {
            match art {
                Art::Ice => (concat!($name, "-ice"), include_bytes!(concat!("../../assets/banners/", $name, "-ice.webp")).as_slice()),
                Art::Restoration => (concat!($name, "-restoration"), include_bytes!(concat!("../../assets/banners/", $name, "-restoration.webp")).as_slice()),
                Art::Shield => (concat!($name, "-shield"), include_bytes!(concat!("../../assets/banners/", $name, "-shield.webp")).as_slice()),
                Art::Fire => (concat!($name, "-fire"), include_bytes!(concat!("../../assets/banners/", $name, "-fire.webp")).as_slice()),
                Art::Lightning => (concat!($name, "-lightning"), include_bytes!(concat!("../../assets/banners/", $name, "-lightning.webp")).as_slice()),
                Art::TwoHanded => (concat!($name, "-two-handed"), include_bytes!(concat!("../../assets/banners/", $name, "-two-handed.webp")).as_slice()),
                Art::Dual => (concat!($name, "-dual"), include_bytes!(concat!("../../assets/banners/", $name, "-dual.webp")).as_slice()),
                Art::Bow => (concat!($name, "-bow"), include_bytes!(concat!("../../assets/banners/", $name, "-bow.webp")).as_slice()),
            }
        };
    }
    match who {
        Companion::Bastian => collection!("bastian"),
        Companion::Mirri => collection!("mirri"),
        Companion::Isobel => collection!("isobel"),
        Companion::Sharp => collection!("sharp"),
        Companion::Azandar => collection!("azandar"),
        Companion::Tanlorin => collection!("tanlorin"),
        Companion::Ember => collection!("ember"),
        Companion::Zerith => collection!("zerith"),
    }
}

fn automatic(build: &Value) -> Option<Art> {
    let first = val(build, "weapon").trim().to_ascii_lowercase();
    let second = val(build, "weapon2").trim().to_ascii_lowercase();
    let melee = |s: &str| matches!(s, "axe" | "dagger" | "mace" | "sword");
    match first.as_str() {
        "ice staff" | "frost staff" => Some(Art::Ice),
        "restoration staff" => Some(Art::Restoration),
        "inferno staff" | "fire staff" => Some(Art::Fire),
        "lightning staff" => Some(Art::Lightning),
        "battle axe" | "battleaxe" | "greatsword" | "maul" | "two-handed" => Some(Art::TwoHanded),
        "bow" => Some(Art::Bow),
        "sword and shield" | "sword & shield" => Some(Art::Shield),
        "dual wield" => Some(Art::Dual),
        "shield" if melee(&second) => Some(Art::Shield),
        w if melee(w) && second == "shield" => Some(Art::Shield),
        w if melee(w) && melee(&second) => Some(Art::Dual),
        _ => None,
    }
}

pub fn mode(c: &Value) -> &'static str {
    match val(c, "bannerMode") {
        "Minimal" => "Minimal",
        "Custom" => "Custom",
        saved if has_art(c) => fixed_modes().find(|name| *name == saved).unwrap_or("Automatic"),
        _ => "Automatic",
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Source<'a> { BuiltIn(Art), Custom(&'a str) }

fn source(c: &Value) -> Option<Source<'_>> {
    match mode(c) {
        "Minimal" => None,
        "Custom" => {
            let data = val(c, "bannerJpeg");
            (!data.is_empty() && data.len() <= 4_000_000).then_some(Source::Custom(data))
        }
        "Automatic" if has_art(c) => automatic(active(c)).map(Source::BuiltIn),
        fixed => OPTIONS.into_iter().find(|(_, name)| *name == fixed)
            .map(|(art, _)| Source::BuiltIn(art)),
    }
}

// Re-encode to omit the local path and camera metadata. Store in the companion
// record alongside the independent portrait so full workspace backups carry both.
pub fn import(bytes: &[u8]) -> Result<String> {
    let im = decode(bytes)?;
    let im = if im.width() > 1920 || im.height() > 1440 {
        im.thumbnail(1920, 1440)
    } else { im };
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88)
        .encode_image(&im.into_rgb8()).map_err(|e| e.to_string())?;
    if out.len() > 3_000_000 {
        return Err("Choose a smaller screenshot.".into());
    }
    Ok(STANDARD.encode(out))
}

pub const CROP: [&str; 3] = ["bannerZoom", "bannerX", "bannerY"];
pub fn crop(c: &Value) -> [u16; 3] {
    let read = |i: usize, default: u64, min, max| c[CROP[i]].as_u64()
        .unwrap_or(default).clamp(min, max) as u16;
    [read(0, 100, 100, 300), read(1, 50, 0, 100), read(2, 50, 0, 100)]
}

fn frame(im: &DynamicImage, [zoom, x, y]: [u16; 3]) -> Handle {
    let (w, h) = im.dimensions();
    let scale = (w as f32 / 14.).min(h as f32 / 5.) * 100. / zoom as f32;
    let cw = ((14. * scale).round() as u32).clamp(1, w);
    let ch = ((5. * scale).round() as u32).clamp(1, h);
    let rgba = im.crop_imm((w-cw)*u32::from(x)/100, (h-ch)*u32::from(y)/100, cw, ch).into_rgba8();
    Handle::from_rgba(cw, ch, rgba.into_raw())
}

struct Entry {
    key: String,
    original: Option<DynamicImage>,
    crop: [u16; 3],
    handle: Option<Handle>,
}

#[derive(Default)]
pub struct Cache(RefCell<Option<Entry>>);
impl Cache {
    pub fn get(&self, c: &Value) -> Option<Handle> {
        let src = source(c)?;
        let key = match src {
            Source::BuiltIn(art) => asset(companion(c)?, art).0,
            Source::Custom(data) => data,
        };
        let mut slot = self.0.borrow_mut();
        if slot.as_ref().is_none_or(|e| e.key != key) {
            let im = match src {
                Source::BuiltIn(art) => decode(asset(companion(c)?, art).1).ok(),
                Source::Custom(data) => STANDARD.decode(data).ok()
                    .and_then(|b| decode(&b).ok())
                    .filter(|im| im.width() <= 1920 && im.height() <= 1440),
            };
            let handle = im.as_ref().map(|im| frame(im, [100,50,50]));
            *slot = Some(Entry {
                key: key.into(), handle, crop: [100,50,50],
                original: if matches!(src, Source::Custom(_)) { im } else { None },
            });
        }
        let entry = slot.as_mut()?;
        if let Some(im) = &entry.original {
            let next = crop(c);
            if entry.crop != next {
                entry.handle = Some(frame(im, next));
                entry.crop = next;
            }
        }
        entry.handle.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn automatic_follows_active_build_and_fixed_keeps_live_data() {
        let mut c = json!({"id":"comp_sharp","weapon":"Ice Staff","builds":[
            {"id":"a","weapon":"Frost Staff","role":"Tank"},
            {"id":"b","weapon":"Restoration Staff","role":"Healer"},
            {"id":"c","weapon":"Unknown"}]});
        let cache = Cache::default();
        assert!(cache.get(&c).is_none());
        c["activeBuildId"] = json!("a");
        assert!(source(&c) == Some(Source::BuiltIn(Art::Ice)));
        assert!(cache.get(&c).is_some());
        c["activeBuildId"] = json!("b");
        assert!(source(&c) == Some(Source::BuiltIn(Art::Restoration)));
        assert!(cache.get(&c).is_some());
        c["bannerMode"] = json!("Fixed · Ice staff");
        assert!(source(&c) == Some(Source::BuiltIn(Art::Ice)));
        assert_eq!(super::super::role(&c), "Healer");
        c["bannerMode"] = json!("Minimal");
        assert!(cache.get(&c).is_none());
        c["bannerMode"] = json!("Automatic");
        c["activeBuildId"] = json!("c");
        assert!(cache.get(&c).is_none());
        c["activeBuildId"] = json!("a");
        c["id"] = json!("comp_unknown");
        assert!(cache.get(&c).is_none());
    }

    #[test]
    fn all_fixed_images_decode_and_match_automatic_equipment() {
        let cache = Cache::default();
        let roster = [
            ("comp_bastian", "Bastian Hallix", Companion::Bastian),
            ("comp_mirri", "Mirri Elendis", Companion::Mirri),
            ("comp_isobel", "Isobel Veloise", Companion::Isobel),
            ("comp_sharp", "Sharp-as-Night", Companion::Sharp),
            ("comp_azandar", "Azandar al-Cybiades", Companion::Azandar),
            ("comp_tanlorin", "Tanlorin", Companion::Tanlorin),
            ("comp_ember", "Ember", Companion::Ember),
            ("comp_zerith", "Zerith-var", Companion::Zerith),
        ];
        let mut keys = std::collections::HashSet::new();
        for (art, label) in OPTIONS {
            for (id, name, expected) in roster {
                let c = json!({"id":id, "bannerMode":label});
                assert_eq!(companion(&c), Some(expected));
                assert_eq!(companion(&json!({"name":name})), Some(expected));
                assert!(source(&c) == Some(Source::BuiltIn(art)));
                assert!(cache.get(&c).is_some(), "{name} {label}");
                let key = asset(expected, art).0;
                assert_eq!(cache.0.borrow().as_ref().unwrap().key, key);
                assert!(keys.insert(key), "Duplicate banner key {key}");
            }
        }
        assert_eq!(keys.len(), roster.len() * OPTIONS.len());
        for (first, second, expected) in [
            ("Sword", "Shield", Art::Shield), ("Shield", "Mace", Art::Shield),
            ("Axe", "Dagger", Art::Dual), ("Sword", "Sword", Art::Dual),
            ("Bow", "", Art::Bow), ("Battle Axe", "", Art::TwoHanded),
            ("Greatsword", "", Art::TwoHanded), ("Maul", "", Art::TwoHanded),
            ("Inferno Staff", "", Art::Fire), ("Fire Staff", "", Art::Fire),
            ("Lightning Staff", "", Art::Lightning), ("Ice Staff", "", Art::Ice),
            ("Restoration Staff", "", Art::Restoration),
        ] {
            assert_eq!(automatic(&json!({"weapon":first,"weapon2":second})), Some(expected));
        }
        assert!(automatic(&json!({"weapon":"Shield","weapon2":"Shield"})).is_none());
        assert!(automatic(&json!({"weapon":"Sword"})).is_none());
    }

    #[test]
    fn automatic_switches_collections_for_the_same_weapon() {
        let cache = Cache::default();
        for (id, key) in [
            ("comp_ember", "ember-lightning"),
            ("comp_zerith", "zerith-lightning"),
            ("comp_ember", "ember-lightning"),
        ] {
            let c = json!({"id":id, "activeBuildId":"storm",
                "builds":[{"id":"storm","weapon":"Lightning Staff"}]});
            assert!(cache.get(&c).is_some());
            assert_eq!(cache.0.borrow().as_ref().unwrap().key, key);
        }
    }

    #[test]
    fn tanlorin_automatic_resolves_their_own_art() {
        let c = json!({"name":"Tanlorin", "activeBuildId":"tank",
            "builds":[{"id":"tank","weapon":"Ice Staff"}]});
        let cache = Cache::default();
        assert!(cache.get(&c).is_some());
        assert_eq!(cache.0.borrow().as_ref().unwrap().key, "tanlorin-ice");
    }

    #[test]
    fn screenshot_survives_serialization_and_invalid_data_falls_back() {
        let cache = Cache::default();
        let mut c = json!({"bannerMode":"Custom","bannerJpeg":import(asset(Companion::Sharp, Art::Ice).1).unwrap(),
            "photo":"separate","bannerZoom":999,"bannerX":40,"bannerY":80});
        c = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(crop(&c), [300,40,80]);
        assert!(cache.get(&c).is_some());
        c["bannerJpeg"] = json!("invalid");
        assert!(cache.get(&c).is_none());
        assert_eq!(c["photo"], "separate");
    }
}

pub(crate) fn landscape(c:&Value)->Option<DynamicImage>{
    let art=match source(c){Some(Source::BuiltIn(a))=>a,_=>automatic(active(c)).unwrap_or(Art::Ice)};
    decode(asset(companion(c)?,art).1).ok()
}
