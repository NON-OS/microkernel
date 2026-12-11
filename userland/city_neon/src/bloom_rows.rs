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
//! A bloom layer read a row of the frame at a time, and which of its rows
//! a frame row reads.

use super::{join, Layer};

impl Layer {
    /// The two layer rows row `y` of a frame `scale` times its size reads.
    pub fn sources(&self, y: usize, scale: usize) -> (usize, usize) {
        let fy = (y * 16 / scale).saturating_sub(8);
        ((fy / 16).min(self.h - 1), (fy / 16 + 1).min(self.h - 1))
    }

    /// Whether layer row `y` holds the same pixels in `self` and `other`.
    pub fn same_row(&self, other: &Layer, y: usize) -> bool {
        self.px[y * self.w..(y + 1) * self.w] == other.px[y * other.w..(y + 1) * other.w]
    }

    /// Row `y` of a frame `scale` times the size of the layer, `w` pixels wide,
    /// read as `at` reads each pixel, into `out`: the vertical blend of the row is
    /// worked once instead of once a pixel.
    pub fn row(&self, y: usize, scale: usize, w: usize, out: &mut alloc::vec::Vec<u32>) {
        out.clear();
        let fy = (y * 16 / scale).saturating_sub(8);
        let (y0, ay) = ((fy / 16).min(self.h - 1), (fy % 16) as u32);
        let y1 = (fy / 16 + 1).min(self.h - 1);
        let (r0, r1) = (&self.px[y0 * self.w..][..self.w], &self.px[y1 * self.w..][..self.w]);
        let col: alloc::vec::Vec<[u32; 3]> = (0..self.w)
            .map(|x| core::array::from_fn(|k| r0[x][k] * (16 - ay) + r1[x][k] * ay))
            .collect();
        for x in 0..w {
            let fx = (x * 16 / scale).saturating_sub(8);
            let (x0, ax) = ((fx / 16).min(self.w - 1), (fx % 16) as u32);
            let x1 = (fx / 16 + 1).min(self.w - 1);
            let c: [u32; 3] =
                core::array::from_fn(|k| (col[x0][k] * (16 - ax) + col[x1][k] * ax) / 256);
            out.push(join(c));
        }
    }

    /// Columns `x0` to `x1` (exclusive) of `row` row, into `out` from 0:
    /// each pixel as `row` gives it, working only the layer columns they read.
    pub fn row_span(&self, y: usize, scale: usize, (x0, x1): (usize, usize), out: &mut alloc::vec::Vec<u32>) {
        out.clear();
        let fy = (y * 16 / scale).saturating_sub(8);
        let (y0, ay) = ((fy / 16).min(self.h - 1), (fy % 16) as u32);
        let y1 = (fy / 16 + 1).min(self.h - 1);
        let (r0, r1) = (&self.px[y0 * self.w..][..self.w], &self.px[y1 * self.w..][..self.w]);
        let lx = |x: usize| ((x * 16 / scale).saturating_sub(8) / 16).min(self.w - 1);
        let first = lx(x0);
        let last = (lx(x1.max(x0 + 1) - 1) + 1).min(self.w - 1);
        let col: alloc::vec::Vec<[u32; 3]> = (first..=last)
            .map(|x| core::array::from_fn(|k| r0[x][k] * (16 - ay) + r1[x][k] * ay))
            .collect();
        for x in x0..x1 {
            let fx = (x * 16 / scale).saturating_sub(8);
            let (c0, ax) = ((fx / 16).min(self.w - 1), (fx % 16) as u32);
            let c1 = (fx / 16 + 1).min(self.w - 1);
            let c: [u32; 3] = core::array::from_fn(|k| (col[c0 - first][k] * (16 - ax) + col[c1 - first][k] * ax) / 256);
            out.push(join(c));
        }
    }
}
