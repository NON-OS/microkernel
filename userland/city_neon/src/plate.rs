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
//! The plate over the head of a person (art bible, section 7): a dark panel
//! with a bar in the colour of what the person is doing, the letter of its
//! role in that colour, its number in white, a lit underline and a tick
//! pointing down to the head below it.

use super::gbuf::{kind, Gbuf, Texel};
use super::glyphs::digit;
use super::palette::*;

/// The role letters, 3 by 5 like the digits: B for builder, P for planner.
const LETTERS: [[u8; 5]; 2] = [[6, 5, 6, 5, 6], [6, 5, 6, 4, 4]];

fn letter(planner: bool, x: i64, y: i64) -> bool {
    (0..3).contains(&x)
        && (0..5).contains(&y)
        && LETTERS[planner as usize][y as usize] >> (2 - x) & 1 == 1
}

/// Plates stand over everything, so a person behind a wall is still named.
const OVER: i32 = i32::MAX;

/// How wide the plate for agent `id` is: the bar, the letter, a gap and
/// four pixels a digit.
pub fn width(id: u16) -> i64 {
    8 + (id.checked_ilog10().unwrap_or(0) as i64 + 1) * 4
}

/// The plate whose bottom middle is (x, y).
pub fn plate(g: &mut Gbuf, (x, y): (i64, i64), (id, planner): (u16, bool), t: u32) {
    let digits: alloc::vec::Vec<u8> = alloc::format!("{id}").bytes().map(|b| b - b'0').collect();
    let w = width(id);
    let x0 = x - w / 2;
    let glow = Texel { albedo: t, emit: ramp(t).hot };
    let white = Texel { albedo: INK, emit: scale(INK, 150) };
    let panel = Texel { albedo: mix(VOID, NIGHT, 160), emit: scale(ramp(t).spill, 30) };
    g.put((x, y + 1), OVER, kind::LEFT, 18, glow);
    for py in 0..8 {
        for px in 0..w {
            // Text rows run from the top, five of them above the underline.
            let (ty, lx, dx) = (5 - py, px - 3, px - 8);
            let n = (dx / 4) as usize;
            let tx = match () {
                _ if py == 0 => Texel { albedo: t, emit: ramp(t).core },
                _ if px < 2 => glow,
                _ if letter(planner, lx, ty) => glow,
                _ if dx >= 0 && n < digits.len() && dx % 4 < 3 && digit(digits[n], dx % 4, ty) => {
                    white
                }
                _ => panel,
            };
            g.put((x0 + px, y - py), OVER, kind::LEFT, 18, tx);
        }
    }
}
