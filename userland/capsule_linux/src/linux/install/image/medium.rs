//! The install medium: the app images the stick of a full image carries in
//! its tools partition, which vfs serves read only at /toolchains, under
//! `linux/` with the mirror's names (`<hex pin>.chunks`, `<hex pin>.image`),
//! so the folder tools/nonos-mirror-folder makes is laid there as it is. The
//! kernel checks each 64 KiB of it against the root it was built with; this
//! trusts none of that: a list is taken only when it is the one the pin
//! names, a chunk only when the list holds it. Nothing read here is copied
//! into the cache, whose volume is RAM on a live start.

use alloc::vec::Vec;

use nonos_app_image::ChunkList;
use nonos_app_skeleton::clients::vfs::{self, VfsStream};
use nonos_libc::mk_getpid;

use super::named::hex;

const DIR: &[u8] = b"/toolchains/linux";
/// The longest list: one row per 64 KiB chunk of a 1 GiB image (cache.rs).
const LIST_MAX: u32 = 32 + 32 * 16384;

fn at(pin: &[u8; 32], ext: &[u8]) -> Vec<u8> {
    [DIR, b"/", hex(pin).as_bytes(), ext].concat()
}

/// The list of `pin` on the medium, when it is the list the pin names.
pub fn list(pin: &[u8; 32]) -> Option<Vec<u8>> {
    let raw = vfs::read_file(mk_getpid(), &at(pin, b".chunks"), LIST_MAX).ok()?;
    ChunkList::parse(&raw, pin).is_ok().then_some(raw)
}

/// Whether the medium carries the image of `list` whole, by its length.
pub fn present(pin: &[u8; 32], list: &ChunkList) -> bool {
    matches!(vfs::stat(mk_getpid(), &at(pin, b".image")), Ok((len, false)) if len == list.total)
}

/// Chunk `i` of the image of `pin` from the medium, when the list holds it.
pub fn chunk(pin: &[u8; 32], list: &ChunkList, i: usize) -> Option<Vec<u8>> {
    let r = list.range(i)?;
    let len = u32::try_from(r.end - r.start).ok()?;
    let mut stream = VfsStream::open(mk_getpid(), &at(pin, b".image")).ok()?;
    let bytes = stream.read_window(r.start, len).ok()?;
    list.holds(i, &bytes).then_some(bytes)
}
