// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Wallpapers read back out of the store of this boot, for the picture
//! behind the screens and the previews of setup. The image carries them
//! once, in the collection, and each is held to its signed pin before a
//! byte of it is decoded. A boot whose store has none gets no picture.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{store_settled, VfsStream};
use nonos_libc::{mk_getpid, mk_munmap, slice::service::mmap_fresh};
use nonos_toolkit::image::jpeg::decode_jpeg_argb8888;
use nonos_wallpapers::{file_path, Pin, COLLECTION, PINS};

use crate::screen::art::{bake, WORK};
use crate::screen::picture::{half, SIZE};

const PROT_READ_WRITE: u32 = 0x3;

/// Private zeroed pages holding `count` pixels, given back when dropped.
struct Pixels {
    at: *mut u8,
    count: usize,
}

impl Pixels {
    fn map(count: usize) -> Option<Self> {
        let at = mmap_fresh(count.checked_mul(4)?, PROT_READ_WRITE).ok()?;
        if (at as isize) <= 0 {
            return None;
        }
        Some(Self { at, count })
    }

    fn get(&mut self) -> &mut [u32] {
        // SAFETY: `map` made a page-aligned private mapping of `count`
        // pixels, zeroed, that only this value refers to.
        unsafe { core::slice::from_raw_parts_mut(self.at as *mut u32, self.count) }
    }

    fn leak(self) -> &'static [u32] {
        let (at, count) = (self.at, self.count);
        core::mem::forget(self);
        // SAFETY: as in `get`, and with `self` forgotten nothing unmaps or
        // writes the pages again.
        unsafe { core::slice::from_raw_parts(at as *const u32, count) }
    }
}

impl Drop for Pixels {
    fn drop(&mut self) {
        let _ = mk_munmap(self.at, self.count * 4);
    }
}

/// Whether `bytes` are the file `pin` was made from, and nothing else.
pub fn is_pinned(pin: &Pin, bytes: &[u8]) -> bool {
    bytes.len() == pin.len as usize && nonos_hash::sha256(bytes) == pin.sha256
}

/// Whether the store of this boot has loaded, or never will: until then a
/// wallpaper it holds reads as missing.
pub fn settled() -> bool {
    store_settled() != Ok(false)
}

/// The file of wallpaper `index`, its bytes the pinned ones.
fn wallpaper(index: usize) -> Option<Vec<u8>> {
    let pin = PINS.get(index)?;
    let me = mk_getpid();
    let bytes = match VfsStream::open(me, COLLECTION.as_bytes()) {
        Ok(mut all) => all.read_window(u64::from(pin.offset), pin.len),
        // An installed disk carries each wallpaper it kept alone.
        Err(_) => VfsStream::open(me, file_path(pin).as_bytes()).ok()?.read_window(0, pin.len),
    }
    .ok()?;
    is_pinned(pin, &bytes).then_some(bytes)
}

/// The wallpaper behind the screens: the one kernel setup, which runs just
/// before, stands on. It stays the same whichever the desktop starts with.
pub const BEHIND: &[u8] = b"nonos-processor-night";

/// Where that is among the wallpapers.
pub fn behind() -> Option<usize> {
    PINS.iter().position(|pin| pin.slug == BEHIND)
}

/// The picture behind the screens on a canvas `w` by `h` in rows of `spx`
/// pixels, shaded for text. Kept for as long as the capsule runs.
pub fn backdrop(spx: usize, w: u32, h: u32) -> Option<&'static [u32]> {
    let jpeg = wallpaper(behind()?)?;
    let mut work = Pixels::map(WORK)?;
    let mut out = Pixels::map(spx.checked_mul(h as usize)?)?;
    bake(&jpeg, out.get(), spx, (w, h), work.get()).then(|| out.leak())
}

/// Wallpaper `index` at half its size, `screen::picture::SIZE`.
pub fn preview(index: usize) -> Option<Vec<u32>> {
    let jpeg = wallpaper(index)?;
    let mut work = Pixels::map(WORK)?;
    let size = decode_jpeg_argb8888(&jpeg, work.get()).ok()?;
    (size.width == 2 * SIZE.0 && size.height == 2 * SIZE.1).then(|| half(work.get())).flatten()
}
