use std::{
    fs::{self, File, OpenOptions},
    io,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
};
pub fn private_dir(path: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
}
pub fn reader(path: &Path) -> io::Result<File> {
    File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
}
pub fn lock(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
}
pub fn create(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
}
pub fn publish(source: &Path, dest: &Path, replace: bool) -> io::Result<()> {
    if replace {
        fs::rename(source, dest)?;
    } else {
        #[cfg(target_os = "linux")]
        {
            use rustix::fs::{renameat_with, RenameFlags, CWD};
            renameat_with(CWD, source, CWD, dest, RenameFlags::NOREPLACE)?;
        }
        #[cfg(target_os = "macos")]
        {
            use std::{ffi::CString, os::unix::ffi::OsStrExt};
            let src = CString::new(source.as_os_str().as_bytes())?;
            let dst = CString::new(dest.as_os_str().as_bytes())?;
            // Both NUL-terminated paths stay alive through the call. Never replace a prior export.
            if unsafe { libc::renamex_np(src.as_ptr(), dst.as_ptr(), libc::RENAME_EXCL) } != 0 {
                return Err(io::Error::last_os_error());
            }
        }
    }
    sync_dir(dest.parent().unwrap_or(Path::new(".")))
}
pub fn sync_dir(p: &Path) -> io::Result<()> {
    File::open(if p.as_os_str().is_empty() {
        Path::new(".")
    } else {
        p
    })?
    .sync_all()
}
pub fn is_link(p: &Path) -> bool {
    p.is_symlink()
}
