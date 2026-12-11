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

//! `get_char_bitmap`: the 8x16 glyph for an ASCII byte, chosen from the
//! upper, lower, digit and symbol tables, with a default glyph otherwise.

use super::{lower, num, special, sym, upper};

pub(in crate::sys::boot_log) fn get_char_bitmap(ch: u8) -> [u8; 16] {
    match ch {
        b'A'..=b'Z' => upper::get(ch),
        b'a'..=b'z' => lower::get(ch),
        b'0'..=b'9' => num::get(ch),
        b' ' | b'!' | b'"' | b'#' | b'$' | b'%' | b'&' | b'\'' | b'(' | b')' => sym::get_basic(ch),
        b'*' | b'+' | b',' | b'-' | b'.' | b'/' => sym::get_math(ch),
        b':' | b';' | b'<' | b'=' | b'>' | b'?' | b'@' => sym::get_punct(ch),
        b'[' | b'\\' | b']' | b'^' | b'_' | b'`' | b'{' | b'|' | b'}' | b'~' => {
            sym::get_bracket(ch)
        }
        0xD8 => special::get_oslash(),
        _ => special::get_default(),
    }
}
