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

//! `read_image_bytes`: copies bytes from the kernel image read-only part,
//! boot header through rodata, refusing any range outside it.

use super::image_range::{inside, read_only_end};
use crate::memory::layout;

/// `N` bytes of the kernel image read-only part from `start`, copied out:
/// from the start of the image (the boot header, at the head of the text
/// segment) to the end of rodata. A range outside it is refused, so no
/// caller can read an address that is not mapped for the life of the kernel.
pub fn read_image_bytes<const N: usize>(start: usize) -> Result<[u8; N], &'static str> {
    let lo = layout::kernel_start() as usize;
    let hi = read_only_end(layout::kernel_sections().iter().map(|s| (s.rw, s.end)));
    if !inside(start, N, lo, hi) {
        return Err("Range is not in the kernel's read-only image");
    }
    let mut out = [0u8; N];
    for (i, b) in out.iter_mut().enumerate() {
        // SAFETY: start + i lies in [kernel_start, end of rodata) (`inside`,
        // above): the boot header, text and rodata, mapped by the loader for
        // the life of the kernel. A volatile byte read forms no reference, so a
        // scoped write-protect lift elsewhere cannot race a borrow here.
        *b = unsafe { ((start + i) as *const u8).read_volatile() };
    }
    Ok(out)
}
