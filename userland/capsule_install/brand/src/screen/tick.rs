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

//! The tick beside what is kept, drawn as two strokes.

use super::canvas::Canvas;

/// The strokes, in 24ths of the side of the square the tick is drawn in.
const STROKES: [[(i64, i64); 2]; 2] = [[(3, 13), (9, 19)], [(9, 19), (21, 5)]];
/// Half the width of a stroke, in 48ths.
const HALF: i64 = 3;

/// A tick in the square of `side` pixels at (x, y).
pub fn draw(cv: &mut Canvas, x: u32, y: u32, side: u32, argb: u32) {
    for dy in 0..side.min(cv.l.height.saturating_sub(y)) {
        for dx in 0..side.min(cv.l.width.saturating_sub(x)) {
            // Four samples each way in a pixel.
            let mut hit = 0;
            for n in 0..16i64 {
                let at = |d: u32, s: i64| (i64::from(d) * 8 + 2 * s + 1) * 24;
                hit += u32::from(inside(at(dx, n % 4), at(dy, n / 4), i64::from(side) * 8));
            }
            let i = (y + dy) as usize * cv.spx + (x + dx) as usize;
            if let Some(p) = cv.buf.get_mut(i).filter(|_| hit != 0) {
                *p = mix(*p, argb, hit);
            }
        }
    }
}

/// Whether a point, in `side`ths of a 24th, lies on either stroke.
fn inside(px: i64, py: i64, side: i64) -> bool {
    STROKES.iter().any(|&[(ax, ay), (bx, by)]| {
        let (ax, ay) = (ax * side, ay * side);
        let (vx, vy) = (bx * side - ax, by * side - ay);
        let (wx, wy) = (px - ax, py - ay);
        let len2 = vx * vx + vy * vy;
        let t = (wx * vx + wy * vy).clamp(0, len2);
        let (ex, ey) = (wx - vx * t / len2, wy - vy * t / len2);
        4 * (ex * ex + ey * ey) <= (HALF * side) * (HALF * side)
    })
}

fn mix(bg: u32, fg: u32, of_16: u32) -> u32 {
    let ch = |s: u32| (((bg >> s) & 0xFF) * (16 - of_16) + ((fg >> s) & 0xFF) * of_16) / 16;
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}
