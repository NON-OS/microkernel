//! The install medium's catalogue contents and Debian packages, at
//! /toolchains/linux as the image's NONOS-TOOLS bundle `linux` lays them
//! (tools/nonos_dev_image/medium.py): a content as `<pin>.tar`, `<pin>` the
//! hex of the market's BLAKE3, and a package by its pool file's name. Read
//! whole; stick.rs decides whether they are taken.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{self, VfsStream};
use nonos_libc::mk_getpid;

use super::image::named::hex;

const DIR: &[u8] = b"/toolchains/linux";
/// The largest file taken from the medium: a content or a package is read
/// whole into memory, as one from the network is.
const MOST: u64 = 256 << 20;
/// One read of the stream.
const WINDOW: u32 = 1 << 20;

fn whole(path: &[u8]) -> Option<Vec<u8>> {
    let pid = mk_getpid();
    let (len, dir) = vfs::stat(pid, path).ok()?;
    if dir || len == 0 || len > MOST {
        return None;
    }
    let mut stream = VfsStream::open(pid, path).ok()?;
    let mut out = Vec::new();
    out.try_reserve_exact(len as usize).ok()?;
    while (out.len() as u64) < len {
        let ask = core::cmp::min(u64::from(WINDOW), len - out.len() as u64) as u32;
        let got = stream.read_window(out.len() as u64, ask).ok()?;
        if got.is_empty() {
            return None;
        }
        out.extend_from_slice(&got);
    }
    Some(out)
}

/// The content of `pin` as the medium holds it, unchecked.
pub fn content(pin: &[u8; 32]) -> Option<Vec<u8>> {
    whole(&[DIR, b"/", hex(pin).as_bytes(), b".tar"].concat())
}

/// The package named `name` (stick::medium_name) as the medium holds it, unchecked.
pub fn package(name: &str) -> Option<Vec<u8>> {
    whole(&[DIR, b"/", name.as_bytes()].concat())
}

/// Whether the medium holds a file named `name`.
pub fn holds(name: &str) -> bool {
    matches!(vfs::stat(mk_getpid(), &[DIR, b"/", name.as_bytes()].concat()), Ok((n, false)) if n > 0)
}
