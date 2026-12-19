use std::{fs, io::ErrorKind, path::PathBuf, sync::atomic::{AtomicU64, Ordering}};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

/// Atomically reserve a workspace independent of clock resolution.
pub(crate) fn temp_dir(prefix: &str) -> PathBuf {
    loop {
        let seq = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("{prefix}-{}-{seq}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return path,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("Cannot create test directory: {e}"),
        }
    }
}

#[test]
fn parallel_workspaces_are_unique() {
    let paths: Vec<_> = (0..16)
        .map(|_| std::thread::spawn(|| temp_dir("eso-parallel-test")))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|t| t.join().unwrap())
        .collect();
    assert_eq!(paths.iter().collect::<std::collections::HashSet<_>>().len(), paths.len());
    for path in paths {
        fs::remove_dir_all(path).unwrap();
    }
}
