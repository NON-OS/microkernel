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

//! How many terminal cells a character takes, and which characters are never
//! written to the terminal as they are.
//!
//! The widths come from the Unicode Character Database (`width_table`,
//! written by `tools/nonos-unicode-width/gen.py`): two cells for East Asian
//! Wide and Fullwidth, none for the nonspacing and enclosing marks a
//! terminal draws over the cell before, one for the rest. A terminal built
//! on an older Unicode may still draw a character added since one cell off;
//! the editor never writes a byte the terminal would act on, so nothing
//! worse follows.

/// A character the editor shows escaped rather than writing it: the C0 and
/// C1 controls and DEL, which a terminal acts on, and the bidirectional and
/// invisible format characters, which make a line read differently from what
/// it holds.
pub fn is_unsafe(c: char) -> bool {
    let u = c as u32;
    u < 0x20
        || u == 0x7F
        || (0x80..=0x9F).contains(&u)
        || (0x200B..=0x200F).contains(&u)
        || (0x202A..=0x202E).contains(&u)
        || (0x2060..=0x2069).contains(&u)
        || u == 0xFEFF
}

use super::width_table::{WIDE, ZERO};

fn within(table: &[(u32, u32)], u: u32) -> bool {
    table
        .binary_search_by(|&(lo, hi)| {
            if hi < u {
                core::cmp::Ordering::Less
            } else if lo > u {
                core::cmp::Ordering::Greater
            } else {
                core::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// Cells a safe character takes: 0, 1 or 2. An unsafe character is shown by
/// `escaped`, whose width is its own.
pub fn width(c: char) -> usize {
    let u = c as u32;
    if u < 0x300 {
        return 1;
    }
    if within(ZERO, u) {
        0
    } else if within(WIDE, u) {
        2
    } else {
        1
    }
}

/// Whether `c` is drawn over the cell before rather than in its own.
pub fn is_mark(c: char) -> bool {
    !is_unsafe(c) && width(c) == 0
}

/// The visible form of an unsafe character, or of a mark with nothing to
/// draw over: `^X` for a C0 control and DEL, `<U+XXXX>` for the rest.
/// Written into `buf`, which it returns a slice of.
pub fn escaped(c: char, buf: &mut [u8; 10]) -> &[u8] {
    let u = c as u32;
    if u < 0x20 || u == 0x7F {
        buf[0] = b'^';
        buf[1] = (u as u8) ^ 0x40;
        return &buf[..2];
    }
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let digits = if u > 0xFFFFF {
        6
    } else if u > 0xFFFF {
        5
    } else {
        4
    };
    buf[..3].copy_from_slice(b"<U+");
    for i in 0..digits {
        buf[3 + i] = HEX[((u >> (4 * (digits - 1 - i))) & 0xF) as usize];
    }
    buf[3 + digits] = b'>';
    &buf[..4 + digits]
}

/// Cells `c` takes as the editor draws it on its own.
pub fn shown_width(c: char) -> usize {
    if !is_unsafe(c) {
        return width(c);
    }
    let mut buf = [0u8; 10];
    escaped(c, &mut buf).len()
}
