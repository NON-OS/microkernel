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
//! The alphabet of Byte-level BPE: every byte stands for one printable character,
//! the bytes that print as themselves for themselves and the rest for the
//! characters from U+0100 up, in byte order, as GPT-2 laid it out.

fn prints(b: u8) -> bool {
    matches!(b, b'!'..=b'~' | 0xA1..=0xAC | 0xAE..=0xFF)
}

/// The character byte `b` stands for.
pub fn char_of(b: u8) -> char {
    if prints(b) {
        return b as char;
    }
    let before = (0..b).filter(|x| !prints(*x)).count() as u32;
    char::from_u32(0x100 + before).unwrap_or('\u{FFFD}')
}

/// The byte character `c` stands for, if it stands for one.
pub fn byte_of(c: char) -> Option<u8> {
    let v = c as u32;
    match v {
        0..=0xFF if prints(v as u8) => Some(v as u8),
        0x100..=0x143 => (0..=255u8).filter(|x| !prints(*x)).nth((v - 0x100) as usize),
        _ => None,
    }
}
