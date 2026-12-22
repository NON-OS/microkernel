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
//! The leaves of a JSON tree: a string, with the escapes JSON names (a
//! surrogate pair joined) and the UTF-8 it holds as it stands, a number taken as one token, and the whitespace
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
                s.push(match esc {
                    b'"' | b'\\' | b'/' => esc as char,
                    b'b' => '\u{8}',
                    b'f' => '\u{c}',
                    b'n' => '\n',
                    b'r' => '\r',
                    b't' => '\t',
                    b'u' => unit(b, pos)?,
                    _ => return None,
                });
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

/// Four hex digits at `pos`, advancing past them.
fn hex4(b: &[u8], pos: &mut usize) -> Option<u32> {
    let digits = b.get(*pos..*pos + 4)?;
    *pos += 4;
    digits.iter().try_fold(0, |n, &d| Some(n * 16 + char::from(d).to_digit(16)?))
}

/// The character a `\u` escape names, its digits at `pos`. A high surrogate
/// joins the low one escaped right after it; one left alone is U+FFFD.
fn unit(b: &[u8], pos: &mut usize) -> Option<char> {
    let n = hex4(b, pos)?;
    if (0xD800..0xDC00).contains(&n) && b.get(*pos..*pos + 2) == Some(b"\\u") {
        let mut at = *pos + 2;
        if let Some(lo @ 0xDC00..=0xDFFF) = hex4(b, &mut at) {
            *pos = at;
            return char::from_u32(0x10000 + ((n - 0xD800) << 10) + (lo - 0xDC00));
        }
    }
    Some(char::from_u32(n).unwrap_or('\u{fffd}'))
}
