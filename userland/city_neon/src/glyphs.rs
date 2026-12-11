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
//! The sign lettering of the city (art bible, section 5): 5 by 7 pixel
//! capitals, digits and the marks file names use, drawn as neon tube. Each
//! row is five bits, the leftmost the highest.

const FONT: [(u8, [u8; 7]); 41] = [
    (b'A', [14, 17, 17, 31, 17, 17, 17]),
    (b'B', [30, 17, 17, 30, 17, 17, 30]),
    (b'C', [14, 17, 16, 16, 16, 17, 14]),
    (b'D', [28, 18, 17, 17, 17, 18, 28]),
    (b'E', [31, 16, 16, 30, 16, 16, 31]),
    (b'F', [31, 16, 16, 30, 16, 16, 16]),
    (b'G', [14, 17, 16, 23, 17, 17, 15]),
    (b'H', [17, 17, 17, 31, 17, 17, 17]),
    (b'I', [14, 4, 4, 4, 4, 4, 14]),
    (b'J', [7, 2, 2, 2, 2, 18, 12]),
    (b'K', [17, 18, 20, 24, 20, 18, 17]),
    (b'L', [16, 16, 16, 16, 16, 16, 31]),
    (b'M', [17, 27, 21, 21, 17, 17, 17]),
    (b'N', [17, 17, 25, 21, 19, 17, 17]),
    (b'O', [14, 17, 17, 17, 17, 17, 14]),
    (b'P', [30, 17, 17, 30, 16, 16, 16]),
    (b'Q', [14, 17, 17, 17, 21, 18, 13]),
    (b'R', [30, 17, 17, 30, 20, 18, 17]),
    (b'S', [15, 16, 16, 14, 1, 1, 30]),
    (b'T', [31, 4, 4, 4, 4, 4, 4]),
    (b'U', [17, 17, 17, 17, 17, 17, 14]),
    (b'V', [17, 17, 17, 17, 17, 10, 4]),
    (b'W', [17, 17, 17, 21, 21, 21, 10]),
    (b'X', [17, 17, 10, 4, 10, 17, 17]),
    (b'Y', [17, 17, 10, 4, 4, 4, 4]),
    (b'Z', [31, 1, 2, 4, 8, 16, 31]),
    (b'0', [14, 17, 19, 21, 25, 17, 14]),
    (b'1', [4, 12, 4, 4, 4, 4, 14]),
    (b'2', [14, 17, 1, 2, 4, 8, 31]),
    (b'3', [31, 2, 4, 2, 1, 17, 14]),
    (b'4', [2, 6, 10, 18, 31, 2, 2]),
    (b'5', [31, 16, 30, 1, 1, 17, 14]),
    (b'6', [6, 8, 16, 30, 17, 17, 14]),
    (b'7', [31, 1, 2, 4, 8, 8, 8]),
    (b'8', [14, 17, 17, 14, 17, 17, 14]),
    (b'9', [14, 17, 17, 15, 1, 2, 12]),
    (b'.', [0, 0, 0, 0, 0, 12, 12]),
    (b'_', [0, 0, 0, 0, 0, 0, 31]),
    (b'-', [0, 0, 0, 31, 0, 0, 0]),
    (b'/', [1, 1, 2, 4, 8, 16, 16]),
    (b' ', [0, 0, 0, 0, 0, 0, 0]),
];

/// A glyph width and height.
pub const W: i64 = 5;
pub const H: i64 = 7;

/// Whether pixel (x, y) of `c` glyph is lit; a letter in either case
/// draws as its capital, and a mark the font lacks as nothing.
pub fn on(c: u8, x: i64, y: i64) -> bool {
    if !(0..W).contains(&x) || !(0..H).contains(&y) {
        return false;
    }
    let c = c.to_ascii_uppercase();
    FONT.iter().find(|g| g.0 == c).is_some_and(|g| g.1[y as usize] >> (W - 1 - x) & 1 == 1)
}

/// Whether the font has `c`.
pub fn has(c: u8) -> bool {
    FONT.iter().any(|g| g.0 == c.to_ascii_uppercase())
}

/// Digits 3 by 5, for the name plates over people: each row three bits.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 3, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

/// Whether pixel (x, y) of digit `d`, 3 by 5, is lit.
pub fn digit(d: u8, x: i64, y: i64) -> bool {
    (0..3).contains(&x)
        && (0..5).contains(&y)
        && DIGITS[d as usize % 10][y as usize] >> (2 - x) & 1 == 1
}
