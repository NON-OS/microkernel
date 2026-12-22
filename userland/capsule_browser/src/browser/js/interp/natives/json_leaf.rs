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
//! The leaves of a JSON tree: a string, its escapes and the UTF-8 it holds
//! read as they stand, a number taken as one token, and the whitespace
//! between tokens.

use alloc::string::String;

use super::{Json, MAX_STRING};

/// The string whose opening quote is at `pos`, advancing past its close.
pub(super) fn string(b: &[u8], pos: &mut usize) -> Option<String> {
    *pos += 1;
    let mut s = String::new();
    loop {
        let ch = *b.get(*pos)?;
        *pos += 1;
        match ch {
            b'"' => return Some(s),
            b'\\' => {
                let esc = *b.get(*pos)?;
                *pos += 1;
                match esc {
                    b'n' => s.push('\n'),
                    b't' => s.push('\t'),
                    b'r' => s.push('\r'),
                    b'u' => {
                        let hex = b.get(*pos..*pos + 4)?;
                        *pos += 4;
                        let n = u32::from_str_radix(core::str::from_utf8(hex).ok()?, 16).ok()?;
                        s.push(char::from_u32(n).unwrap_or('\u{fffd}'));
                    }
                    other => s.push(other as char),
                }
            }
            other if other < 0x80 => s.push(other as char),
            other => {
                // The whole UTF-8 sequence that starts here, as it stands.
                let start = *pos - 1;
                let len = match other {
                    0xC0..=0xDF => 2,
                    0xE0..=0xEF => 3,
                    _ => 4,
                };
                s.push_str(core::str::from_utf8(b.get(start..start + len)?).ok()?);
                *pos = start + len;
            }
        }
        if s.len() > MAX_STRING {
            return None;
        }
    }
}

/// A number: the token taken whole and judged by the float parser.
pub(super) fn number(b: &[u8], pos: &mut usize) -> Option<Json> {
    let start = *pos;
    while *pos < b.len() && matches!(b[*pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
        *pos += 1;
    }
    if start == *pos {
        return None;
    }
    let n = core::str::from_utf8(&b[start..*pos]).ok()?.parse::<f64>().ok()?;
    n.is_finite().then_some(Json::Num(n))
}

/// Steps over the whitespace at `pos`.
pub(super) fn skip_ws(b: &[u8], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}
