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

use alloc::vec::Vec;

use super::brush::Brush;
use super::raster::Raster;

type P = [f32; 2];

/* Scanline fill of a set of subpaths already in device coordinates, over
 * the rows of the raster's band. Each subpath closes implicitly. Crossings
 * at the sample row carry a winding direction so both fill rules evaluate
 * from the same list.
 *
 * The fill is paid for from `work` before it is done: each row it scans
 * costs its edges and the width it may paint. A fill `work` cannot pay for
 * is not painted, and spends what is left, so nothing after it is either. */
pub(super) fn fill_polys(
    r: &mut Raster,
    polys: &[Vec<P>],
    brush: &Brush,
    evenodd: bool,
    work: &mut u64,
) {
    let (mut y_min, mut y_max) = (f32::MAX, f32::MIN);
    let (mut x_min, mut x_max) = (f32::MAX, f32::MIN);
    for p in polys.iter().flatten() {
        (y_min, y_max) = (y_min.min(p[1]), y_max.max(p[1]));
        (x_min, x_max) = (x_min.min(p[0]), x_max.max(p[0]));
    }
    if y_min > y_max {
        return;
    }
    let (band0, band1) = r.rows();
    let y0 = (y_min as i32).max(band0);
    let y1 = ((y_max + 1.0) as i32).min(band1);
    let rows = (y1 - y0).max(0) as u64;
    let span = (x_max.min(r.w as f32) - x_min.max(0.0) + 1.0).max(0.0) as u64;
    let edges = polys.iter().map(|p| p.len() as u64).sum::<u64>();
    if !pay(work, rows.saturating_mul(edges.saturating_add(span))) {
        return;
    }
    let mut xs: Vec<(f32, i32)> = Vec::new();
    for y in y0..y1 {
        let sy = y as f32 + 0.5;
        xs.clear();
        for poly in polys {
            let n = poly.len();
            for i in 0..n {
                let (a, b) = (poly[i], poly[(i + 1) % n]);
                if (a[1] <= sy) == (b[1] <= sy) {
                    continue;
                }
                let t = (sy - a[1]) / (b[1] - a[1]);
                xs.push((a[0] + t * (b[0] - a[0]), if b[1] > a[1] { 1 } else { -1 }));
            }
        }
        xs.sort_by(|p, q| p.0.total_cmp(&q.0));
        let (mut wind, mut inside, mut start) = (0i32, false, 0f32);
        for &(x, dir) in xs.iter() {
            let was = inside;
            wind += dir;
            inside = if evenodd { !was } else { wind != 0 };
            if !was && inside {
                start = x;
            } else if was && !inside {
                let (x0, x1) = ((start + 0.5) as i32, (x + 0.5) as i32);
                for px in x0.max(0)..x1.min(r.w as i32) {
                    if let Some(c) = brush.at(px, y) {
                        r.blend(px, y, c);
                    }
                }
            }
        }
    }
}

/// Take `cost` from `work`; when it cannot be paid, spend it all.
pub(super) fn pay(work: &mut u64, cost: u64) -> bool {
    match work.checked_sub(cost) {
        Some(left) => {
            *work = left;
            true
        }
        None => {
            *work = 0;
            false
        }
    }
}
