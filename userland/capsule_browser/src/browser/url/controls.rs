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
//! Control bytes in an address. Pure, and proven on the host
//! (capsule_browser_proofs::url_controls_tests).
//!
//! The address of a page went into the request line as the page wrote it, so an
//! LF or CR from an attribute or a script ended the request line and
//! started header lines or a second request, which carried the jar
//! cookies for the host (NKA-2026-101). As the URL Standard does, tabs and
//! newlines are now removed before parsing, and every other byte at or
//! below a space, or DEL, is percent-encoded in the path and query.

use alloc::borrow::Cow;
use alloc::string::String;

/// Whether `b` may not stand in a request line as itself.
pub fn is_control(b: u8) -> bool {
    b <= b' ' || b == 0x7F
}

/// `input` without its tabs, line feeds and carriage returns.
pub fn strip_tab_newline(input: &str) -> Cow<'_, str> {
    match input.contains(['\t', '\n', '\r']) {
        true => Cow::Owned(input.chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect()),
        false => Cow::Borrowed(input),
    }
}

/// `path` with every control byte written as %XX.
pub fn encode_controls(path: String) -> String {
    if !path.bytes().any(is_control) {
        return path;
    }
    let mut out = String::with_capacity(path.len() + 8);
    for c in path.chars() {
        match u8::try_from(c).ok().filter(|&b| is_control(b)) {
            Some(b) => {
                const HEX: &[u8; 16] = b"0123456789ABCDEF";
                out.push('%');
                out.push(HEX[usize::from(b >> 4)] as char);
                out.push(HEX[usize::from(b & 15)] as char);
            }
            None => out.push(c),
        }
    }
    out
}
