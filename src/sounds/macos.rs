// Feed the system audio player only generated PCM, never note or attachment data.
fn wav(bytes: &[u8]) -> Vec<u8> {
    let len = bytes.len() as u32;
    let rate = super::RATE as u32;
    let mut data = Vec::with_capacity(bytes.len() + 44);
    data.extend_from_slice(b"RIFF");
    data.extend_from_slice(&(36 + len).to_le_bytes());
    data.extend_from_slice(b"WAVEfmt ");
    data.extend_from_slice(&16u32.to_le_bytes());
    data.extend_from_slice(&[1, 0, 1, 0]);
    data.extend_from_slice(&rate.to_le_bytes());
    data.extend_from_slice(&(rate * 2).to_le_bytes());
    data.extend_from_slice(&[2, 0, 16, 0]);
    data.extend_from_slice(b"data");
    data.extend_from_slice(&len.to_le_bytes());
    data.extend_from_slice(bytes);
    data
}
#[cfg(not(test))]
pub(super) fn local(bytes: &[u8]) {
    use std::{
        io::Write,
        process::Command,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "ecc-{}-{}-{}.wav",
        std::process::id(),
        chrono::Utc::now().timestamp_micros(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let Ok(mut file) = crate::platform::create(&path) else {
        return;
    };
    let ready = file.write_all(&wav(bytes)).is_ok();
    drop(file);
    if ready {
        let _ = Command::new("/usr/bin/afplay").arg(&path).status();
    }
    let _ = std::fs::remove_file(path);
}
#[test]
fn wave_header_and_audio() {
    for cue in super::ALL {
        let pcm = super::render(cue, 75);
        let w = wav(&pcm);
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(&w[24..28], &48000u32.to_le_bytes());
        assert_eq!(&w[40..44], &(pcm.len() as u32).to_le_bytes());
        assert_eq!(pcm, &w[44..]);
    }
}
