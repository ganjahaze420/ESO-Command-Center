// Playback through Linux Mint's desktop sound service, including PipeWire's
// PulseAudio interface. Only the local user session's Unix socket is used.
use std::{
    ffi::{c_char, c_int, c_void, CString},
    os::unix::ffi::OsStrExt,
    ptr,
};
#[repr(C)]
struct SampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}
#[link(name = "libpulse-simple.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn pa_simple_new(
        server: *const c_char,
        name: *const c_char,
        dir: c_int,
        dev: *const c_char,
        stream: *const c_char,
        spec: *const SampleSpec,
        map: *const c_void,
        attr: *const c_void,
        error: *mut c_int,
    ) -> *mut c_void;
    fn pa_simple_write(
        handle: *mut c_void,
        buf: *const c_void,
        len: usize,
        error: *mut c_int,
    ) -> c_int;
    fn pa_simple_drain(handle: *mut c_void, error: *mut c_int) -> c_int;
    fn pa_simple_free(handle: *mut c_void);
}
pub(super) fn local(bytes: &[u8]) {
    let Some(runtime) = dirs::runtime_dir() else {
        return;
    };
    let socket = runtime.join("pulse/native");
    if !socket.is_absolute() {
        return;
    }
    let mut path = b"unix:".to_vec();
    path.extend_from_slice(socket.as_os_str().as_bytes());
    let Ok(server) = CString::new(path) else {
        return;
    };
    let spec = SampleSpec {
        format: 3,
        rate: super::RATE as u32,
        channels: 1,
    }; // PA_SAMPLE_S16LE
       // SAFETY: the C API copies the spec and names on creation, receives
       // a live PCM buffer for the synchronous write and is freed exactly once.
    unsafe {
        let handle = pa_simple_new(
            server.as_ptr(),
            c"ESO Command Center".as_ptr(),
            1,
            ptr::null(),
            c"Interface sounds".as_ptr(),
            &spec,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
        );
        if handle.is_null() {
            return;
        }
        if pa_simple_write(handle, bytes.as_ptr().cast(), bytes.len(), ptr::null_mut()) == 0 {
            pa_simple_drain(handle, ptr::null_mut());
        }
        pa_simple_free(handle);
    }
}
