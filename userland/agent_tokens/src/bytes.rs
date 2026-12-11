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

//! GPT-2 byte-level mapping: every byte as one printable character, so a
//! vocabulary of strings covers every byte sequence. Bytes that print as
//! themselves keep their code; the rest take 256 upward, in byte order.

use alloc::string::String;
use alloc::vec::Vec;

fn prints(b: u8) -> bool {
    matches!(b, b'!'..=b'~' | 0xA1..=0xAC | 0xAE..=0xFF)
}

/// The character byte `b` is written as.
pub fn to_char(b: u8) -> char {
    if prints(b) {
        return char::from(b);
    }
    let shift = (0..b).filter(|x| !prints(*x)).count() as u32;
    char::from_u32(256 + shift).unwrap_or('\u{fffd}')
}

/// The byte character `c` stands for, if it stands for one.
pub fn to_byte(c: char) -> Option<u8> {
    let code = c as u32;
    if code < 256 && prints(code as u8) {
        return Some(code as u8);
    }
    let n = code.checked_sub(256)? as usize;
    (0..=255u8).filter(|x| !prints(*x)).nth(n)
}

/// Bytes written as characters.
pub fn encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| to_char(*b)).collect()
}

/// Characters read back as bytes; one that stands for no byte is kept as its
/// own UTF-8, as the text of a special token is.
pub fn decode(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for c in text.chars() {
        match to_byte(c) {
            Some(b) => out.push(b),
            None => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            }
        }
    }
    out
}
