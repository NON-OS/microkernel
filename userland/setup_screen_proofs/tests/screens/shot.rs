// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! One frame of the wizard: its size and its pixels, opaque ARGB.

pub struct Shot {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u32>,
}

impl Shot {
    /// At half its size, each pixel the mean of four: what a golden of a
    /// frame with the picture in it is kept as, a quarter of the bytes.
    pub fn halved(&self) -> Self {
        let (w, h) = (self.w / 2, self.h / 2);
        let at = |x: u32, y: u32| self.px[(y * self.w + x) as usize];
        let mean = |x: u32, y: u32| {
            let four = [at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)];
            let channel = |s: u32| four.iter().map(|p| p >> s & 0xFF).sum::<u32>() / 4 << s;
            0xFF00_0000 | channel(16) | channel(8) | channel(0)
        };
        let px = (0..h).flat_map(|y| (0..w).map(move |x| mean(2 * x, 2 * y))).collect();
        Self { w, h, px }
    }
}
