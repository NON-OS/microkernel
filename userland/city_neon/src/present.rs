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
//! (art bible, section 6), so its pixels stay square.

use super::render::Neon;

impl Neon {
    /// The picture `k` times larger into `px` (`stride` words a row, `w` by
    /// `h`), its top left at (ox, oy).
    pub fn present(
        &self,
        px: &mut [u32],
        stride: usize,
        (w, h): (usize, usize),
        (ox, oy): (usize, usize),
        k: usize,
    ) {
        let k = k.max(1);
        let (x_end, y_end) = ((ox + self.g.w * k).min(w), (oy + self.g.h * k).min(h));
        if x_end <= ox {
            return;
        }
        // Each picture row is widened once, then that screen row is copied to
        // the k - 1 rows under it: no division a pixel, one copy a row.
        for (row, src) in self.out.chunks_exact(self.g.w).enumerate() {
            let top = oy + row * k;
            if top >= y_end {
                break;
            }
            let Some(dst) = px.get_mut(top * stride + ox..top * stride + x_end) else { return };
            for (i, cell) in dst.chunks_mut(k).enumerate() {
                cell.fill(src[i]);
            }
            for y in top + 1..(top + k).min(y_end) {
                px.copy_within(top * stride + ox..top * stride + x_end, y * stride + ox);
            }
        }
    }
}
