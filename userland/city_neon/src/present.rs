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
        for y in oy..(oy + self.g.h * k).min(h) {
            let src = &self.out[(y - oy) / k * self.g.w..][..self.g.w];
            let Some(dst) = px.get_mut(y * stride..y * stride + w) else { return };
            for x in ox..(ox + self.g.w * k).min(w) {
                dst[x] = src[(x - ox) / k];
            }
        }
    }
}
