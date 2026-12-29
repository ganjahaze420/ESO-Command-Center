//! Offline artwork. Keep only the last viewed source and its current crop in memory.
use super::{active, decode, val, Handle, Result, Value, Engine, STANDARD};
use std::cell::RefCell;
use image::{DynamicImage, GenericImageView};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Art { Ice, Restoration, Shield, Fire, Lightning, TwoHanded, Dual, Bow }

const OPTIONS: [(Art, &str, &[u8]); 8] = [
    (Art::Ice, "Fixed · Ice staff", include_bytes!("../../assets/banners/sharp-ice.webp")),
    (Art::Restoration, "Fixed · Restoration staff", include_bytes!("../../assets/banners/sharp-restoration.webp")),
    (Art::Shield, "Fixed · Sword and shield", include_bytes!("../../assets/banners/sharp-shield.webp")),
    (Art::Fire, "Fixed · Inferno staff", include_bytes!("../../assets/banners/sharp-fire.webp")),
    (Art::Lightning, "Fixed · Lightning staff", include_bytes!("../../assets/banners/sharp-lightning.webp")),
    (Art::TwoHanded, "Fixed · Two-handed", include_bytes!("../../assets/banners/sharp-two-handed.webp")),
    (Art::Dual, "Fixed · Dual wield", include_bytes!("../../assets/banners/sharp-dual.webp")),
    (Art::Bow, "Fixed · Bow", include_bytes!("../../assets/banners/sharp-bow.webp")),
];

pub fn fixed_modes() -> impl Iterator<Item = &'static str> {
    OPTIONS.into_iter().map(|(_, name, _)| name)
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

pub fn sharp(c: &Value) -> bool {
    val(c, "id") == "comp_sharp" || val(c, "name").trim().eq_ignore_ascii_case("Sharp-as-Night")
}

pub fn mode(c: &Value) -> &'static str {
    match val(c, "bannerMode") {
        "Minimal" => "Minimal",
        "Custom" => "Custom",
        saved if sharp(c) => fixed_modes().find(|name| *name == saved).unwrap_or("Automatic"),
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
        "Automatic" if sharp(c) => automatic(active(c)).map(Source::BuiltIn),
        fixed => OPTIONS.into_iter().find(|(_, name, _)| *name == fixed)
            .map(|(art, _, _)| Source::BuiltIn(art)),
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
            Source::BuiltIn(art) => OPTIONS.iter().find(|entry| entry.0 == art)?.1,
            Source::Custom(data) => data,
        };
        let mut slot = self.0.borrow_mut();
        if slot.as_ref().is_none_or(|e| e.key != key) {
            let im = match src {
                Source::BuiltIn(art) => decode(OPTIONS.iter().find(|entry| entry.0 == art)?.2).ok(),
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
        c["id"] = json!("comp_mirri");
        assert!(cache.get(&c).is_none());
    }

    #[test]
    fn all_fixed_images_decode_and_match_automatic_equipment() {
        let cache = Cache::default();
        for (art, label, _) in OPTIONS {
            let c = json!({"id":"comp_sharp","bannerMode":label});
            assert!(source(&c) == Some(Source::BuiltIn(art)));
            assert!(cache.get(&c).is_some(), "{label}");
        }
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
    fn screenshot_survives_serialization_and_invalid_data_falls_back() {
        let cache = Cache::default();
        let mut c = json!({"bannerMode":"Custom","bannerJpeg":import(OPTIONS[0].2).unwrap(),
            "photo":"separate","bannerZoom":999,"bannerX":40,"bannerY":80});
        c = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(crop(&c), [300,40,80]);
        assert!(cache.get(&c).is_some());
        c["bannerJpeg"] = json!("invalid");
        assert!(cache.get(&c).is_none());
        assert_eq!(c["photo"], "separate");
    }
}
