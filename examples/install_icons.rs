//! Install the same compass as the running window at common Linux panel sizes.
fn main() -> std::io::Result<()> {
    let root = std::path::PathBuf::from(std::env::args_os().nth(1).expect("staging directory"));
    let logo = image::load_from_memory(include_bytes!("../assets/compass.png")).expect("compass");
    for size in [16, 22, 24, 32, 48, 64, 96] {
        let dir = root.join(format!("{size}x{size}/apps"));
        std::fs::create_dir_all(&dir)?;
        logo.resize_exact(size, size, image::imageops::FilterType::Lanczos3)
            .save(dir.join("eso-command-center-native.png")).expect("install compass");
    }
    Ok(())
}
