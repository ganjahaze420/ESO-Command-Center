// Windows desktop storage. Files inherit the permissions of the current
// user's LocalAppData directory. Never overwrite another exported backup.
use std::{fs, io, os::windows::ffi::OsStrExt, path::Path};
#[link(name = "kernel32")]
extern "system" {
    fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
}
pub fn publish(source: &Path, dest: &Path, replace: bool) -> io::Result<()> {
    let wide = |p: &Path| {
        p.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>()
    };
    let from = wide(source);
    let to = wide(dest);
    if [&from, &to].iter().any(|p| p[..p.len() - 1].contains(&0)) {
        return Err(io::Error::other("Invalid path"));
    }
    // MOVEFILE_WRITE_THROUGH, with MOVEFILE_REPLACE_EXISTING only for saves.
    let flags = 8 | u32::from(replace);
    // SAFETY: both wide strings are NUL terminated and live throughout the call.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), flags) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
pub fn is_link(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    match fs::symlink_metadata(p) {
        Ok(m) => m.file_attributes() & 0x400 != 0,
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    }
}
pub fn lock(path: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    if is_link(path) {
        return Err(io::Error::other("Unexpected workspace link"));
    }
    fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .custom_flags(0x00200000)
        .open(path)
}

pub fn create(path: &Path) -> io::Result<fs::File> {
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
}
pub fn private_dir(p: &Path) -> io::Result<()> {
    if is_link(p) {
        return Err(io::Error::other("Unexpected folder link"));
    }
    fs::create_dir_all(p)
}
pub fn reader(p: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    if is_link(p) {
        return Err(io::Error::other("Unexpected file link"));
    }
    use std::os::windows::fs::MetadataExt;
    let f = fs::File::options()
        .read(true)
        .custom_flags(0x00200000)
        .open(p)?;
    if f.metadata()?.file_attributes() & 0x400 != 0 {
        return Err(io::Error::other("Unexpected reparse point"));
    }
    Ok(f)
}
// Windows publishes files using MoveFileExW with MOVEFILE_WRITE_THROUGH.
// There is no ordinary directory fsync for the cleanup paths.
pub fn sync_dir(_: &Path) -> io::Result<()> {
    Ok(())
}
