#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
}

pub(super) fn local(samples: &[u8]) {
    if samples.is_empty() {
        return;
    }
    let mut wave = Vec::with_capacity(44 + samples.len());
    let rate = super::RATE as u32;
    let n = samples.len() as u32;
    wave.extend_from_slice(b"RIFF");
    wave.extend_from_slice(&(n + 36).to_le_bytes());
    wave.extend_from_slice(b"WAVEfmt ");
    wave.extend_from_slice(&16u32.to_le_bytes());
    wave.extend_from_slice(&1u16.to_le_bytes());
    wave.extend_from_slice(&1u16.to_le_bytes());
    wave.extend_from_slice(&rate.to_le_bytes());
    wave.extend_from_slice(&(rate * 2).to_le_bytes());
    wave.extend_from_slice(&2u16.to_le_bytes());
    wave.extend_from_slice(&16u16.to_le_bytes());
    wave.extend_from_slice(b"data");
    wave.extend_from_slice(&n.to_le_bytes());
    wave.extend_from_slice(samples);
    // SAFETY: PlaySoundW reads this complete WAV synchronously on the
    // existing audio worker. SND_MEMORY | SND_NODEFAULT uses no files.
    unsafe {
        PlaySoundW(wave.as_ptr().cast(), std::ptr::null_mut(), 0x0004 | 0x0002);
    }
}
