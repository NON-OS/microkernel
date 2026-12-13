// NONOS std args: reads the process argv via the mk_args syscall and
// hands it to the shared Args iterator. argv is NUL-separated bytes.

pub use super::common::Args;

use crate::ffi::OsString;
use crate::string::String;
use crate::vec::Vec;

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const N_MK_ARGS: i64 = tag4(b"MKAR");
const N_MK_CAP_CHECK: i64 = tag4(b"MCCK");
const N_MK_FILE_ROOT: i64 = tag4(b"MFRT");
/// Capability::IPC.
const IPC: u64 = 1 << 3;

unsafe fn mk_args(buf: *mut u8, len: usize) -> i64 {
    let r: i64;
    unsafe {
        r = crate::sys::pal::trap::trap(N_MK_ARGS, buf as u64, len as u64, 0, 0, 0, 0);
    }
    r
}

// The words MkArgs returns, split exactly: NUL separates, and an empty
// argument stays one.
fn raw() -> Vec<Vec<u8>> {
    let needed = unsafe { mk_args(core::ptr::null_mut(), 0) };
    if needed <= 0 {
        return Vec::new();
    }
    let mut buf = crate::vec![0u8; needed as usize];
    let n = unsafe { mk_args(buf.as_mut_ptr(), buf.len()) };
    if n <= 0 {
        return Vec::new();
    }
    buf.truncate(n as usize);
    buf.split(|&b| b == 0).map(<[u8]>::to_vec).collect()
}

// The start header a launcher or a parent puts in front of the arguments:
// "\x01nonos-start/1", then "cwd=<dir>" and "env=<KEY>=<VALUE>" words, then a
// lone "\x01". A first word that is not the header means there is none.
const HEADER: &[u8] = b"\x01nonos-start/1";
const END: &[u8] = b"\x01";

static ARGS: crate::sync::OnceLock<Vec<OsString>> = crate::sync::OnceLock::new();

fn os(b: &[u8]) -> OsString {
    OsString::from(String::from_utf8_lossy(b).into_owned())
}

// The kernel questions of the start rule (pal/nonos/start_dir.rs), both
// about this process, asked only with a pid MkGetPid answered (os.rs gives
// 0 for an error): MCCK and MFRT take integers, and MFRT writes at most
// `len` bytes into the buffer it is given.
fn holds_ipc(pid: u64) -> bool {
    // SAFETY: MCCK takes only integers and writes nothing back.
    pid > 0 && unsafe { crate::sys::pal::trap::trap(N_MK_CAP_CHECK, pid, IPC, 0, 0, 0, 0) == 1 }
}

fn file_root(pid: u64, buf: &mut [u8]) -> i64 {
    let (at, len) = (buf.as_mut_ptr() as u64, buf.len() as u64);
    // SAFETY: the kernel writes at most len bytes at at, inside buf.
    unsafe { crate::sys::pal::trap::trap(N_MK_FILE_ROOT, pid, at, len, 0, 0, 0) }
}

// Run once before main: apply the header and keep the arguments after it.
pub fn init_start() {
    let words = raw();
    let mut rest = &words[..];
    let mut header: &[Vec<u8>] = &[];
    if rest.first().map(Vec::as_slice) == Some(HEADER) {
        if let Some(end) = rest.iter().position(|w| w.as_slice() == END) {
            header = &rest[1..end];
            for word in header {
                if let Some(dir) = word.strip_prefix(b"cwd=") {
                    let dir = crate::path::PathBuf::from(os(dir));
                    crate::sys::pal::cwd::set(crate::sys::pal::cwd::absolute(&dir));
                } else if let Some(kv) = word.strip_prefix(b"env=") {
                    if let Some(i) = kv.iter().position(|&b| b == b'=') {
                        // SAFETY: before main, so no other thread reads the environment.
                        let _ =
                            unsafe { crate::sys::env::setenv(&os(&kv[..i]), &os(&kv[i + 1..])) };
                    }
                }
            }
            rest = &rest[end + 1..];
        }
    }
    let pid = u64::from(crate::sys::pal::os::getpid());
    let ipc = || holds_ipc(pid);
    if let Some(root) = crate::sys::pal::start_dir::start_dir(header, ipc, |b| file_root(pid, b)) {
        let root = crate::path::PathBuf::from(os(&root));
        crate::sys::pal::cwd::set(crate::sys::pal::cwd::absolute(&root));
    }
    let _ = ARGS.set(rest.iter().map(|w| os(w)).collect());
}

pub fn args() -> Args {
    Args::new(ARGS.get().cloned().unwrap_or_default())
}
