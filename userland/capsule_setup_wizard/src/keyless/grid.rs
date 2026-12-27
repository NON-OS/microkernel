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

/*
 * The keys of the keyboard on screen, placed in a box: four rows of the
 * printable US keys, then Shift, Space, Backspace and Enter. Each row is
 * thirteen key widths wide at most. A key sends the code a typed key sends;
 * Shift sends SHIFT, which no keyboard posts, and turns the rows to their
 * shifted keys.
 */

use alloc::vec::Vec;

/* Past every Unicode scalar value, so no key a driver posts is taken for it. */
pub const SHIFT: u32 = char::MAX as u32 + 1;

const WIDE: u32 = 13;
const ROWS: u32 = 5;

const PLAIN: [&[u8]; 4] = [b"`1234567890-=", b"qwertyuiop[]", b"asdfghjkl;'\\", b"zxcvbnm,./"];
const SHIFTED: [&[u8]; 4] = [b"~!@#$%^&*()_+", b"QWERTYUIOP{}", b"ASDFGHJKL:\"|", b"ZXCVBNM<>?"];

/* The last row: label, code sent, width in keys. */
const LAST: [(&[u8], u32, u32); 4] =
    [(b"Shift", SHIFT, 3), (b"Space", 0x20, 5), (b"Backspace", 0x08, 3), (b"Enter", 0x0D, 2)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cap {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub code: u32,
    pub label: &'static [u8],
}

/* The keys in the box at (`x`, `y`), `w` by `h`. */
pub fn caps(x: u32, y: u32, w: u32, h: u32, shift: bool) -> Vec<Cap> {
    let (unit, row_h) = (w / WIDE, h / ROWS);
    let gap = unit / 10;
    let rows = if shift { SHIFTED } else { PLAIN };
    let mut out = Vec::new();
    let mut put = |col: u32, row: u32, span: u32, code: u32, label: &'static [u8]| {
        out.push(Cap {
            x: x + col * unit,
            y: y + row * row_h,
            w: (span * unit).saturating_sub(gap),
            h: row_h.saturating_sub(gap),
            code,
            label,
        });
    };
    for (row, keys) in rows.iter().enumerate() {
        for col in 0..keys.len() {
            put(col as u32, row as u32, 1, u32::from(keys[col]), &keys[col..col + 1]);
        }
    }
    let mut col = 0;
    for (label, code, span) in LAST {
        put(col, ROWS - 1, span, code, label);
        col += span;
    }
    out
}
