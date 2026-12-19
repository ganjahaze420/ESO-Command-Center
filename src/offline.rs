// Linux x86-64. Install before Iced starts any worker threads. Child threads
// inherit the filter. Unix sockets remain available to the local desktop.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub fn install() -> std::io::Result<()> {
    use libc::{sock_filter as F, sock_fprog};
    let load = |k| F {
        code: 0x20,
        k,
        jt: 0,
        jf: 0,
    };
    let equal = |k, jt, jf| F {
        code: 0x15,
        k,
        jt,
        jf,
    };
    let ret = |k| F {
        code: 0x06,
        k,
        jt: 0,
        jf: 0,
    };
    let allowed = ret(libc::SECCOMP_RET_ALLOW);
    let denied = ret(libc::SECCOMP_RET_ERRNO | libc::EACCES as u32);
    // seccomp_data: syscall number at 0 and first argument at 16.
    let mut rules = [
        load(0),
        equal(libc::SYS_socket as u32, 1, 0),
        allowed,
        load(16),
        equal(libc::AF_INET as u32, 1, 0),
        equal(libc::AF_INET6 as u32, 0, 1),
        denied,
        allowed,
    ];
    let prog = sock_fprog {
        len: rules.len() as u16,
        filter: rules.as_mut_ptr(),
    };
    // SAFETY: prctl reads the filter synchronously, and the array remains
    // alive throughout both calls. No user data is passed to the filter.
    unsafe {
        if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
            || libc::prctl(
                libc::PR_SET_SECCOMP,
                libc::SECCOMP_MODE_FILTER,
                &prog as *const sock_fprog,
                0,
                0,
            ) != 0
        {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(all(test, target_os = "linux", target_arch = "x86_64"))]
#[test]
fn blocks_ip_in_worker_threads() {
    std::thread::spawn(|| {
        install().unwrap();
        std::thread::spawn(|| {
            for name in ["127.0.0.1:0", "[::1]:0"] {
                assert_eq!(
                    std::net::TcpListener::bind(name).unwrap_err().kind(),
                    std::io::ErrorKind::PermissionDenied
                );
                assert_eq!(
                    std::net::UdpSocket::bind(name).unwrap_err().kind(),
                    std::io::ErrorKind::PermissionDenied
                );
            }
        })
        .join()
        .unwrap();
    })
    .join()
    .unwrap();
}

// A packaged-build diagnostic. Does not read or change the user's workspace.
pub fn check() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    {
        for address in ["127.0.0.1:0", "[::1]:0"] {
            if !matches!(std::net::TcpListener::bind(address),Err(e) if e.kind()==std::io::ErrorKind::PermissionDenied)
            {
                return Err("IP filter check failed".into());
            }
        }
        println!("IPv4 and IPv6 socket checks passed.");
    }
    let root = std::env::temp_dir().join(format!(
        "eso-offline-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    #[cfg(target_os = "linux")]
    use std::os::unix::fs::DirBuilderExt;
    #[cfg(windows)]
    std::fs::create_dir(&root)?;
    #[cfg(target_os = "linux")]
    std::fs::DirBuilder::new().mode(0o700).create(&root)?;
    let path = root.join("workspace-v1.json");
    let data = crate::setup::fresh();
    crate::store::atomic(&path, &serde_json::to_vec(&data)?)?;
    let saved = crate::store::checked(&std::fs::read(&path)?)?;
    std::fs::remove_file(path)?;
    std::fs::remove_dir(root)?;
    if data != saved
        || crate::crafting::DATA.is_null()
        || crate::crafting::PRODUCTS.is_empty()
        || crate::crafting::GLYPHS.is_empty()
    {
        return Err("Data validation failed".into());
    }
    image::load_from_memory(crate::ICON)?;
    println!("Bundled assets and temporary local save passed.");
    for cue in crate::sounds::ALL {
        if crate::sounds::render(cue, 75).iter().all(|b| *b == 0) {
            return Err("Audio render failed".into());
        }
    }
    println!("All nine fantasy sounds generated locally.");
    Ok(())
}
