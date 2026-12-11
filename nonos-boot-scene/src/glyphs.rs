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

//! Sixteen hex glyphs as strokes on an 8 by 12 grid, the zero slashed as
//! the brand Ø is, drawn by their distance so they stay sharp at any size
//! and soften on demand for depth of field. No bitmap font.

/// Each glyph: up to ten strokes as (x0, y0, x1, y1), y down, and a count.
const G: [([[u8; 4]; 10], usize); 16] = [
    ([[0, 0, 8, 0], [8, 0, 8, 12], [8, 12, 0, 12], [0, 12, 0, 0], [0, 12, 8, 0], Z, Z, Z, Z, Z], 5),
    ([[4, 0, 4, 12], [2, 2, 4, 0], [2, 12, 6, 12], Z, Z, Z, Z, Z, Z, Z], 3),
    ([[0, 0, 8, 0], [8, 0, 8, 6], [8, 6, 0, 6], [0, 6, 0, 12], [0, 12, 8, 12], Z, Z, Z, Z, Z], 5),
    ([[0, 0, 8, 0], [8, 0, 8, 12], [8, 12, 0, 12], [2, 6, 8, 6], Z, Z, Z, Z, Z, Z], 4),
    ([[0, 0, 0, 6], [0, 6, 8, 6], [8, 0, 8, 12], Z, Z, Z, Z, Z, Z, Z], 3),
    ([[8, 0, 0, 0], [0, 0, 0, 6], [0, 6, 8, 6], [8, 6, 8, 12], [8, 12, 0, 12], Z, Z, Z, Z, Z], 5),
    ([[8, 0, 0, 0], [0, 0, 0, 12], [0, 12, 8, 12], [8, 12, 8, 6], [8, 6, 0, 6], Z, Z, Z, Z, Z], 5),
    ([[0, 0, 8, 0], [8, 0, 2, 12], Z, Z, Z, Z, Z, Z, Z, Z], 2),
    ([[0, 0, 8, 0], [8, 0, 8, 12], [8, 12, 0, 12], [0, 12, 0, 0], [0, 6, 8, 6], Z, Z, Z, Z, Z], 5),
    ([[8, 6, 0, 6], [0, 6, 0, 0], [0, 0, 8, 0], [8, 0, 8, 12], [8, 12, 0, 12], Z, Z, Z, Z, Z], 5),
    ([[0, 12, 4, 0], [4, 0, 8, 12], [2, 7, 6, 7], Z, Z, Z, Z, Z, Z, Z], 3),
    (
        [
            [0, 0, 0, 12],
            [0, 0, 6, 0],
            [6, 0, 8, 2],
            [8, 2, 8, 4],
            [8, 4, 6, 6],
            [0, 6, 6, 6],
            [6, 6, 8, 8],
            [8, 8, 8, 10],
            [8, 10, 6, 12],
            [6, 12, 0, 12],
        ],
        10,
    ),
    ([[8, 0, 0, 0], [0, 0, 0, 12], [0, 12, 8, 12], Z, Z, Z, Z, Z, Z, Z], 3),
    (
        [
            [0, 0, 0, 12],
            [0, 0, 5, 0],
            [5, 0, 8, 3],
            [8, 3, 8, 9],
            [8, 9, 5, 12],
            [5, 12, 0, 12],
            Z,
            Z,
            Z,
            Z,
        ],
        6,
    ),
    ([[8, 0, 0, 0], [0, 0, 0, 12], [0, 12, 8, 12], [0, 6, 6, 6], Z, Z, Z, Z, Z, Z], 4),
    ([[8, 0, 0, 0], [0, 0, 0, 12], [0, 6, 6, 6], Z, Z, Z, Z, Z, Z, Z], 3),
];
const Z: [u8; 4] = [0; 4];

/// Distance from (x, y), in grid units, to the strokes of hex digit `n`.
pub fn distance(n: u8, x: f32, y: f32) -> f32 {
    let (strokes, count) = &G[(n & 15) as usize];
    let mut best = f32::MAX;
    for s in &strokes[..*count] {
        let (ax, ay, bx, by) = (s[0] as f32, s[1] as f32, s[2] as f32, s[3] as f32);
        let (dx, dy, px, py) = (bx - ax, by - ay, x - ax, y - ay);
        let h = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let (ex, ey) = (px - dx * h, py - dy * h);
        best = best.min(ex * ex + ey * ey);
    }
    crate::math::sqrt(best)
}
