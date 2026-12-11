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

//! Filling the edges of a path even-odd, four sub-rows a pixel, each span
//! adding the exact share of every pixel it covers.

use crate::path::Edges;

impl Edges {
    /// Fill even-odd into `out`, `w` by `h` coverage bytes, the view box
    /// `vw` by `vh` scaled to fit.
    pub fn fill(&self, vw: f32, vh: f32, w: usize, h: usize, out: &mut [u8]) {
        let (sx, sy) = (w as f32 / vw, h as f32 / vh);
        for y in 0..h {
            let row = &mut out[y * w..(y + 1) * w];
            row.fill(0);
            for sub in 0..4 {
                let vy = (y as f32 + (sub as f32 + 0.5) / 4.0) / sy;
                let mut xs = [0f32; 64];
                let mut n = 0;
                for &(x0, y0, x1, y1) in &self.e[..self.n] {
                    if (vy >= y0.min(y1)) && (vy < y0.max(y1)) && n < xs.len() {
                        xs[n] = (x0 + (vy - y0) * (x1 - x0) / (y1 - y0)) * sx;
                        n += 1;
                    }
                }
                xs[..n].sort_unstable_by(|a, b| a.total_cmp(b));
                for pair in xs[..n].chunks(2).filter(|p| p.len() == 2) {
                    span(row, pair[0], pair[1]);
                }
            }
        }
    }
}

/// Add a quarter of the coverage of [a, b) to the pixels of `row`.
fn span(row: &mut [u8], a: f32, b: f32) {
    let (a, b) = (a.max(0.0), b.min(row.len() as f32));
    if b <= a {
        return;
    }
    let (ia, ib) = (a as usize, (b as usize).min(row.len() - 1));
    for (i, px) in row.iter_mut().enumerate().take(ib + 1).skip(ia) {
        let cover = (b.min(i as f32 + 1.0) - a.max(i as f32)).max(0.0);
        *px = px.saturating_add((cover * 63.75 + 0.5) as u8);
    }
}
