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
//! Colours as the street keeps them, and the picture scaled up whole into
//! the screen.

use super::canvas::Canvas;

pub fn rgb(c: [u8; 3]) -> u32 {
    0xFF00_0000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
}

/// `c` with `k` of 256 of `add` light added, each channel held at 255.
pub fn add(c: u32, add: u32, k: u32) -> u32 {
    let ch = |s: u32| {
        let (a, b) = ((c >> s) & 0xFF, (add >> s) & 0xFF);
        (a + b * k / 256).min(255) << s
    };
    0xFF00_0000 | ch(16) | ch(8) | ch(0)
}

impl Canvas {
    /// The picture `k` times larger, into `out` (`stride` words a row), its
    /// top left at (ox, oy) there, cut to `out` `w` by `h`.
    pub fn present(
        &self,
        out: &mut [u32],
        stride: usize,
        (w, h): (usize, usize),
        (ox, oy): (usize, usize),
        k: usize,
    ) {
        let k = k.max(1);
        for oyy in oy..(oy + self.h * k).min(h) {
            let src = &self.px[(oyy - oy) / k * self.w..][..self.w];
            let Some(dst) = out.get_mut(oyy * stride..oyy * stride + w) else { return };
            for oxx in ox..(ox + self.w * k).min(w) {
                dst[oxx] = src[(oxx - ox) / k];
            }
        }
    }
}
