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

//! A flush into a framebuffer of ten bits a channel: each ARGB8888 pixel of
//! the shadow repacked with red highest, an 8-bit channel in the top 8 bits
//! of its field, as the kernel console packs it, so the picture keeps its
//! colours when the driver takes the screen from it.

use super::fb::Fb;
use nonos_gfx_serve::Shadow;
use nonos_gfx_wire::Rect;

/// `0xAARRGGBB` as the x2r10g10b10 word the panel scans out.
pub fn pack(argb: u32) -> u32 {
    (argb & 0xFF_0000) << 6 | (argb & 0xFF00) << 4 | (argb & 0xFF) << 2
}

impl Fb {
    /// Copy `r` of `shadow` in; one that passes either picture is skipped
    /// whole.
    pub(super) fn ten_bit_in(&self, r: &Rect, shadow: &Shadow) {
        let whole = r.inside(self.width, self.height) && r.inside(shadow.width, shadow.height);
        if !whole {
            return;
        }
        let (x, w) = (r.x as usize * 4, r.width as usize * 4);
        for y in r.y as usize..r.y as usize + r.height as usize {
            let at = y * shadow.stride as usize + x;
            let Some(row) = shadow.bytes.get(at..at + w) else {
                return;
            };
            // SAFETY: `Fb::new` held every row's pixels inside the mapping,
            // and the rectangle is inside the mode.
            let out = unsafe { self.base.add(y * self.stride as usize + x) } as *mut u32;
            for (i, px) in row.chunks_exact(4).enumerate() {
                let word = pack(u32::from_le_bytes([px[0], px[1], px[2], px[3]]));
                // SAFETY: within the row checked above, and `Fb::new` held the
                // base and the stride to four bytes; the panel reads it, so volatile.
                unsafe { out.add(i).write_volatile(word.to_le()) };
            }
        }
    }
}
