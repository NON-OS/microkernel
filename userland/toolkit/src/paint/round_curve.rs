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

//! The curves of a rounded outline's corner row (round_stroke.rs): pixel
//! by pixel from each side until the outline or its hole is whole, and the
//! colour each pixel takes at its coverage.

use super::round_ring::Ring;
use super::PaintBuffer;

impl<'a> PaintBuffer<'a> {
    /// Columns 0..lo: nothing up to the outer curve, then pixel by pixel
    /// until the outline is whole to `lo` (off the hole) or the hole is
    /// (on it), which then holds, as both coverages only rise there.
    pub(super) fn left_curve(&mut self, g: &Ring, row: u32, y: u32, lo: u32) {
        for col in g.first_lit(row, 0, lo)..lo {
            let (outer, inner) = (g.outer(col, row), g.inner(col, row));
            if outer == 255 && inner == 255 {
                return;
            }
            if outer == 255 && !g.hole_row(row) {
                self.blend_rect(g.x + col, y, lo - col, 1, g.argb);
                return;
            }
            self.mixed(g, (col, y), outer.saturating_sub(inner));
        }
    }

    /// Columns hi..w, the mirror of `left_curve`, walked from the right.
    pub(super) fn right_curve(&mut self, g: &Ring, row: u32, y: u32, hi: u32) {
        for col in (hi..g.lit_end(row, hi, g.w)).rev() {
            let (outer, inner) = (g.outer(col, row), g.inner(col, row));
            if outer == 255 && inner == 255 {
                return;
            }
            if outer == 255 && !g.hole_row(row) {
                self.blend_rect(g.x + hi, y, col + 1 - hi, 1, g.argb);
                return;
            }
            self.mixed(g, (col, y), outer.saturating_sub(inner));
        }
    }

    pub(super) fn ring_px(&mut self, g: &Ring, row: u32, y: u32, cols: core::ops::Range<u32>) {
        for col in cols {
            self.mixed(g, (col, y), g.coverage(col, row));
        }
    }

    /// The colour at `cov` of 255 on column `col` of buffer row `y`.
    pub(super) fn mixed(&mut self, g: &Ring, (col, y): (u32, u32), cov: u32) {
        if cov != 0 {
            let (a, rgb) = ((g.argb >> 24) & 0xFF, g.argb & 0x00FF_FFFF);
            self.blend_px(g.x + col, y, ((a * cov / 255) << 24) | rgb);
        }
    }
}
