use serde_json::Value;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Reminder,
    Step,
    Task,
    Goal,
    Achievement,
    Undo,
    Income,
    Expense,
    Reconcile,
    Transfer,
}
use Cue::*;
mod instruments;
pub fn volume(settings: &Value) -> u8 {
    settings["nativeSoundVolume"]
        .as_u64()
        .unwrap_or(75)
        .min(100) as u8
}
pub fn channel(cue: Cue) -> usize {
    match cue {
        Reminder | Task | Step | Undo => 0,
        Goal => 1,
        Achievement => 2,
        Income | Expense | Reconcile | Transfer => 3,
    }
}
pub fn levels(settings: &Value) -> [u8; 4] {
    std::array::from_fn(|i| settings["cueLevels"][i].as_u64().unwrap_or(100).min(100) as u8)
}
pub fn gain(master: u8, levels: [u8; 4], cue: Cue) -> u8 {
    ((u16::from(master.min(100)) * u16::from(levels[channel(cue)].min(100)) + 50) / 100) as u8
}
pub fn audible(master: bool, volume: u8) -> bool {
    master && volume > 0
}

pub fn enabled(data: &Value, cue: Cue) -> bool {
    let key = match cue {
        Income | Expense | Reconcile | Transfer => "nativeEconomySounds",
        Achievement => "achievementSound",
        _ => "nativeTaskSounds",
    };
    let s = &data["settings"];
    audible(data["soundEnabled"] != false, gain(volume(s), levels(s), cue)) && s[key] != false
}
pub fn notify(data: &Value, cue: Cue) {
    if enabled(data, cue) {
        let s = &data["settings"];
        play(cue, gain(volume(s), levels(s), cue))
    }
}

// Capture the actual event stream in tests without opening an audio device.
#[cfg(test)]
thread_local! {static EVENTS:std::cell::RefCell<Vec<Cue>>=const {std::cell::RefCell::new(Vec::new())};}
#[cfg(test)]
pub fn take() -> Vec<Cue> {
    EVENTS.with(|e| e.take())
}
#[cfg(test)]
pub fn play(cue: Cue, volume: u8) {
    if !audible(true, volume) {
        return;
    }
    EVENTS.with(|e| e.borrow_mut().push(cue))
}
#[cfg(not(test))]
pub fn play(cue: Cue, volume: u8) {
    if !audible(true, volume) {
        return;
    }
    // Allow immediate check/uncheck pairs without spawning unlimited players.
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);
    if ACTIVE
        .fetch_update(Relaxed, Relaxed, |n| (n < 4).then_some(n + 1))
        .is_err()
    {
        return;
    }
    if std::thread::Builder::new()
        .spawn(move || {
            chime(cue, volume);
            ACTIVE.fetch_sub(1, Relaxed);
        })
        .is_err()
    {
        ACTIVE.fetch_sub(1, Relaxed);
    }
}

const RATE: usize = 48000;
pub(crate) const ALL: [Cue; 10] = [
    Reminder,
    Task,
    Step,
    Undo,
    Goal,
    Achievement,
    Income,
    Expense,
    Transfer,
    Reconcile,
];
pub(crate) fn render(cue: Cue, volume: u8) -> Vec<u8> {
    if volume == 0 {
        return vec![];
    }
    let pcm = instruments::render(cue);
    // Boost quiet cues while retaining headroom for overlapping events.
    let peak=pcm.iter().map(|v|v.unsigned_abs()).max().unwrap_or(0).max(1) as f32;
    let boost=(14500. / peak).min(2.5);
    pcm.into_iter().map(|x|(f32::from(x)*boost).round() as i16)
        .flat_map(|x| ((x as i32 * volume.min(100) as i32 / 100) as i16).to_le_bytes())
        .collect()
}
#[cfg(test)]
#[path = "sounds/macos.rs"]
mod mac_tests;
#[cfg(not(test))]
#[cfg_attr(windows, path = "sounds/windows.rs")]
#[cfg_attr(target_os = "linux", path = "sounds/linux.rs")]
#[cfg_attr(target_os = "macos", path = "sounds/macos.rs")]
mod output;
#[cfg(not(test))]
fn chime(cue: Cue, volume: u8) {
    output::local(&render(cue, volume))
}
#[test]
fn profiles_and_mute_controls() {
    use serde_json::json;
    for cue in ALL {
        assert!(!enabled(&json!({"soundEnabled":false}), cue));
        assert!(!enabled(&json!({"settings":{"nativeSoundVolume":0}}), cue));
    }
    let data = json!({"settings":{"nativeTaskSounds":false}});
    assert!(!enabled(&data, Undo));
    assert!(enabled(&data, Income));
    let data = json!({"settings":{"nativeEconomySounds":false}});
    assert!(enabled(&data, Undo));
    assert!(!enabled(&data, Transfer));
}

#[test]
fn all_cues_render_locally() {
    let mut unique = std::collections::HashSet::new();
    for cue in ALL {
        let buf = render(cue, 100);
        let peak = |bytes: &[u8]| {
            bytes
                .chunks_exact(2)
                .map(|p| i16::from_le_bytes([p[0], p[1]]).unsigned_abs())
                .max()
                .unwrap()
        };
        assert!((2500..=14500).contains(&peak(&buf)));
        assert_eq!(peak(&render(cue, 50)), peak(&buf) / 2);
        assert!(render(cue, 0).is_empty());
        if let Some(folder) = std::env::var_os("ESO_RENDER_SOUNDS") {
            std::fs::write(
                std::path::PathBuf::from(folder).join(format!("{cue:?}.pcm")),
                render(cue, 75),
            )
            .unwrap();
        }
        assert!(unique.insert(buf));
    }
    assert_eq!(unique.len(), ALL.len());
}
