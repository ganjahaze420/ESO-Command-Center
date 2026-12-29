//! Offline artwork. Keep only the last viewed source and its current crop in memory.
use super::{active, decode, val, Handle, Result, Value, Engine, STANDARD};
use std::cell::RefCell;
use image::{DynamicImage, GenericImageView};

const ICE: &[u8] = include_bytes!("../../assets/banners/sharp-ice.webp");
const REST: &[u8] = include_bytes!("../../assets/banners/sharp-restoration.webp");
pub const TANK: &str = "Fixed · Ice staff";
pub const HEAL: &str = "Fixed · Restoration staff";

pub fn sharp(c: &Value) -> bool {
    val(c, "id") == "comp_sharp" || val(c, "name").trim().eq_ignore_ascii_case("Sharp-as-Night")
}

pub fn mode(c: &Value) -> &'static str {
    match val(c, "bannerMode") {
        "Minimal" => "Minimal",
        "Custom" => "Custom",
        TANK if sharp(c) => TANK,
        HEAL if sharp(c) => HEAL,
        _ => "Automatic",
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Source<'a> { Ice, Restoration, Custom(&'a str) }

fn source(c: &Value) -> Option<Source<'_>> {
    match mode(c) {
        "Minimal" => None,
        "Custom" => {
            let data = val(c, "bannerJpeg");
            (!data.is_empty() && data.len() <= 4_000_000).then_some(Source::Custom(data))
        }
        TANK => Some(Source::Ice),
        HEAL => Some(Source::Restoration),
        _ if sharp(c) => match val(active(c), "weapon").trim().to_ascii_lowercase().as_str() {
            "ice staff" | "frost staff" => Some(Source::Ice),
            "restoration staff" => Some(Source::Restoration),
            _ => None,
        },
        _ => None,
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
            Source::Ice => ":ice",
            Source::Restoration => ":restoration",
            Source::Custom(data) => data,
        };
        let mut slot = self.0.borrow_mut();
        if slot.as_ref().is_none_or(|e| e.key != key) {
            let im = match src {
                Source::Ice => decode(ICE).ok(),
                Source::Restoration => decode(REST).ok(),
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
            {"id":"c","weapon":"Bow"}]});
        let cache = Cache::default();
        assert!(cache.get(&c).is_none());
        c["activeBuildId"] = json!("a");
        assert!(source(&c) == Some(Source::Ice));
        assert!(cache.get(&c).is_some());
        c["activeBuildId"] = json!("b");
        assert!(source(&c) == Some(Source::Restoration));
        assert!(cache.get(&c).is_some());
        c["bannerMode"] = json!(TANK);
        assert!(source(&c) == Some(Source::Ice));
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
    fn screenshot_survives_serialization_and_invalid_data_falls_back() {
        let cache = Cache::default();
        let mut c = json!({"bannerMode":"Custom","bannerJpeg":import(ICE).unwrap(),
            "photo":"separate","bannerZoom":999,"bannerX":40,"bannerY":80});
        c = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(crop(&c), [300,40,80]);
        assert!(cache.get(&c).is_some());
        c["bannerJpeg"] = json!("invalid");
        assert!(cache.get(&c).is_none());
        assert_eq!(c["photo"], "separate");
    }
}
