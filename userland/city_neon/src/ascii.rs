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
//! The ASCII look: the lit picture set in type. Each cell of 4 by 8 of its
//! pixels becomes one character on the screen, k times larger: a character
//! as bright as the cell, or a stroke along an edge through it, in the
//! colour of its brightest pixel over a dim ground of its own colour.

use super::ascii_face::{FALLING, FLAT, RAMP, RISING, UPRIGHT};

/// The size of a cell in picture pixels.
pub const CELL: (usize, usize) = (4, 8);
/// How bright a cell must be to carry a character at all: the night
/// between towers stays empty, not a field of dots.
const FLOOR: i32 = 28;
/// How much brighter one half of a cell must be than the other for its
/// character to be the stroke of an edge.
const EDGE: i32 = 48;

/// The brightness of a pixel, 0 to 255.
fn lum(p: u32) -> i32 {
    let (r, g, b) = ((p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF);
    ((r * 54 + g * 183 + b * 19) >> 8) as i32
}

/// `c` at `k` of 256 of its brightness, each channel at most 255.
fn scale(c: u32, k: u32) -> u32 {
    let ch = |s: u32| (((c >> s) & 0xFF) * k / 256).min(255) << s;
    ch(16) | ch(8) | ch(0)
}

/// What one cell draws: its character, its ink and its ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Type {
    pub face: u8,
    pub ink: u32,
    pub ground: u32,
}

/// The character for the cell of `pixels` (rows of `CELL.0`, any count).
pub fn set(pixels: &[u32]) -> Type {
    let (cw, n) = (CELL.0, pixels.len().max(1));
    let rows = n / cw;
    let (mut sum, mut halves, mut top) = ([0u32; 3], [0i32; 4], (0i32, 0u32));
    for (i, &p) in pixels.iter().enumerate() {
        let l = lum(p);
        for (c, s) in sum.iter_mut().zip([16, 8, 0]) {
            *c += (p >> s) & 0xFF;
        }
        halves[usize::from(i % cw >= cw / 2)] += l;
        halves[2 + usize::from(i / cw >= rows.max(1) / 2)] += l;
        if l >= top.0 {
            top = (l, p & 0x00FF_FFFF);
        }
    }
    let avg = (sum[0] / n as u32) << 16 | (sum[1] / n as u32) << 8 | (sum[2] / n as u32);
    let l = lum(avg);
    let half = (n as i32 / 2).max(1);
    let (gx, gy) = ((halves[1] - halves[0]) / half, (halves[3] - halves[2]) / half);
    let bright = (l + top.0) / 2;
    let face = if bright < FLOOR {
        RAMP[0]
    } else if gx.abs().max(gy.abs()) > EDGE {
        if gx.abs() > 2 * gy.abs() {
            UPRIGHT
        } else if gy.abs() > 2 * gx.abs() {
            FLAT
        } else if (gx > 0) == (gy > 0) {
            RISING
        } else {
            FALLING
        }
    } else {
        RAMP[(1 + (bright - FLOOR) as usize / 18).min(RAMP.len() - 1)]
    };
    // The ink is the hue of the brightest pixel, raised so a dim cell still reads.
    let peak = ((top.0 as u32) * 5 / 4 + 64).min(255);
    let ink = scale(top.1, peak * 256 / (top.0 as u32).max(1).max(peak / 2));
    Type { face, ink, ground: scale(avg, 72) }
}
