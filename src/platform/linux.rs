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
    use rustix::fs::{renameat_with, RenameFlags, CWD};
    if replace {
        fs::rename(source, dest)?;
    } else {
        renameat_with(CWD, source, CWD, dest, RenameFlags::NOREPLACE)?;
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
