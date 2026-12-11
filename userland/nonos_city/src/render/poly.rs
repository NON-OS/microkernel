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
//! Filling a convex polygon a row at a time, solid or blended: shadows,
//! slab faces and anything else that is not a box.

use super::frame::Frame;

/// The span of row `y` inside the convex polygon `pts`, if it crosses it.
fn row_span(pts: &[(i32, i32)], y: i32) -> Option<(i32, i32)> {
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        if y < a.1.min(b.1) || y >= a.1.max(b.1) {
            continue;
        }
        let x = a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1);
        lo = lo.min(x);
        hi = hi.max(x);
    }
    (lo <= hi).then_some((lo, hi + 1))
}

/// Fills `pts`, a convex polygon in either winding, with `c` at `alpha` of
/// 256 (256 paints it solid).
pub fn fill_convex(f: &mut Frame, pts: &[(i32, i32)], c: u32, alpha: u32) {
    let top = pts.iter().map(|p| p.1).min().unwrap_or(0).max(0);
    let bot = pts.iter().map(|p| p.1).max().unwrap_or(0).min(f.height());
    for y in top..bot {
        let Some((x0, x1)) = row_span(pts, y) else { continue };
        if alpha >= 256 {
            f.hspan(y, x0, x1, c);
        } else {
            f.blend_span(y, x0, x1, c, alpha);
        }
    }
}
