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
//! The lit picture scaled up whole onto the screen, at a zoom of 1, 2 or 4
//! (art bible, section 6), so its pixels stay square; or a picture of its
//! size made from it (the City graded copy), with alternate screen rows
//! dimmed as they are written.

use alloc::vec::Vec;

use super::render::Neon;

impl Neon {
    /// The picture `k` times larger into `px` (`stride` words a row, `w` by
    /// `h`), its top left at (ox, oy).
    pub fn present(
        &self,
        px: &mut [u32],
        stride: usize,
        size: (usize, usize),
        at: (usize, usize),
        k: usize,
    ) {
        self.present_from(&self.out, (px, stride), size, at, k, 256);
    }

    /// As `present`, from `pic`, a picture the size of this one, with every
    /// odd screen row at `odd` of 256 of its brightness (256 leaves it).
    pub fn present_from(
        &self,
        pic: &[u32],
        (px, stride): (&mut [u32], usize),
        (w, h): (usize, usize),
        (ox, oy): (usize, usize),
        k: usize,
        odd: u32,
    ) {
        let k = k.max(1);
        let (x_end, y_end) = ((ox + self.g.w * k).min(w), (oy + self.g.h * k).min(h));
        if x_end <= ox {
            return;
        }
        // Each picture row is widened once, and dimmed once when a row it
        // covers is odd; then copied to the k screen rows it covers.
        let (mut bright, mut dim) = (Vec::with_capacity(x_end - ox), Vec::new());
        for (row, src) in pic.chunks_exact(self.g.w).take(self.g.h).enumerate() {
            let top = oy + row * k;
            if top >= y_end {
                break;
            }
            bright.clear();
            // Each picture pixel repeated k times, cut at the screen edge:
            // the same row as indexing by i / k, without a division a pixel.
            let wide = src.iter().flat_map(|&c| core::iter::repeat_n(c, k));
            bright.extend(wide.take(x_end - ox));
            if odd < 256 {
                dim.clear();
                dim.extend(bright.iter().map(|&c| c >> 24 << 24 | darker(c, odd)));
            }
            for y in top..(top + k).min(y_end) {
                let line = if odd < 256 && y % 2 == 1 { &dim } else { &bright };
                let Some(dst) = px.get_mut(y * stride + ox..y * stride + x_end) else { return };
                dst.copy_from_slice(line);
            }
        }
    }
}

/// `c` colour at `k` of 256 of its brightness, channel by channel.
fn darker(c: u32, k: u32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 0xFF) * k / 256) & 0xFF) << s;
    ch(16) | ch(8) | ch(0)
}
