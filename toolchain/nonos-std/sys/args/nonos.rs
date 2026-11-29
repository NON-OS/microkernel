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

// Run once before main: apply the header and keep the arguments after it.
pub fn init_start() {
    let words = raw();
    let mut rest = &words[..];
    if rest.first().map(Vec::as_slice) == Some(HEADER) {
        if let Some(end) = rest.iter().position(|w| w.as_slice() == END) {
            for word in &rest[1..end] {
                if let Some(dir) = word.strip_prefix(b"cwd=") {
                    let dir = crate::path::PathBuf::from(os(dir));
                    crate::sys::pal::cwd::set(crate::sys::pal::cwd::absolute(&dir));
                } else if let Some(kv) = word.strip_prefix(b"env=") {
                    if let Some(i) = kv.iter().position(|&b| b == b'=') {
                        // SAFETY: before main, so no other thread reads the environment.
                        let _ = unsafe { crate::sys::env::setenv(&os(&kv[..i]), &os(&kv[i + 1..])) };
                    }
                }
            }
            rest = &rest[end + 1..];
        }
    }
    let _ = ARGS.set(rest.iter().map(|w| os(w)).collect());
}

pub fn args() -> Args {
    Args::new(ARGS.get().cloned().unwrap_or_default())
}
