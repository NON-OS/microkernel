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
//! A bloom layer read a row of the frame at a time, which of its rows a
//! frame row reads, and which frame pixels read a layer pixel (`reads`),
//! so the relight lights again exactly the pixels a changed layer moves.

use super::{join, Layer};

/// The frame columns (or rows), `first..end`, that read layer column (or
/// row) `l` of a layer `lw` long, the frame `scale` times it and `n` long,
/// as `Layer::row` reads it. Frame column x reads layer columns c and c + 1,
/// c = (x * 16 / scale - 8) / 16 (0 below 8), both held to the last: c is
/// at least k from the first x with x * 16 / scale >= 16k + 8, so l is read
/// from where c reaches l - 1 to where it passes l, and the last column to
/// the end of the frame.
pub fn reads(l: usize, lw: usize, scale: usize, n: usize) -> (usize, usize) {
    let from = |k: usize| if k == 0 { 0 } else { ((16 * k + 8) * scale).div_ceil(16).min(n) };
    let end = if l + 1 >= lw { n } else { from(l + 1) };
    (from(l.saturating_sub(1)), end)
}

/// Mark in `dirty` (a `w` by `h` frame) every pixel that reads one of the
/// layer pixels `moved` of a layer `lw` by `lh`, the frame `scale` times it.
pub(crate) fn mark(
    dirty: &mut [bool],
    (w, h): (usize, usize),
    moved: &[(usize, usize)],
    (lw, lh, scale): (usize, usize, usize),
) {
    for &(lx, ly) in moved {
        let (x0, x1) = reads(lx, lw, scale, w);
        let (y0, y1) = reads(ly, lh, scale, h);
        for y in y0..y1 {
            dirty[y * w + x0..y * w + x1].fill(true);
        }
    }
}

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
    pub fn row_span(
        &self,
        y: usize,
        scale: usize,
        (x0, x1): (usize, usize),
        out: &mut alloc::vec::Vec<u32>,
    ) {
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
            let c: [u32; 3] = core::array::from_fn(|k| {
                (col[c0 - first][k] * (16 - ax) + col[c1 - first][k] * ax) / 256
            });
            out.push(join(c));
        }
    }
}
