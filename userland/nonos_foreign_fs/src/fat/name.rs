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

//! Names on a FAT volume: the 8.3 short name with its case bits, the long
//! name in UTF-16 pieces with the checksum that ties it to its short entry,
//! and the comparison a path lookup makes, which ignores case as FAT does.

use alloc::string::String;

/// The checksum a long name carries of the 11 bytes of its short name.
pub(super) fn checksum(short: &[u8]) -> u8 {
    short[..11].iter().fold(0u8, |s, &b| s.rotate_right(1).wrapping_add(b))
}

fn part(out: &mut String, bytes: &[u8], lower: bool) {
    for (i, &b) in bytes.iter().enumerate() {
        let b = if i == 0 && b == 0x05 { 0xE5 } else { b };
        let c = match b {
            0x20..=0x7E if lower => (b as char).to_ascii_lowercase(),
            0x20..=0x7E => b as char,
            _ => char::REPLACEMENT_CHARACTER,
        };
        out.push(c);
    }
    while out.ends_with(' ') {
        out.pop();
    }
}

/// The short name of a raw entry: base, a dot and the extension when there
/// is one, each in lower case when the case bits of the entry say so.
pub(super) fn short(raw: &[u8]) -> String {
    let mut out = String::new();
    part(&mut out, &raw[..8], raw[12] & 0x08 != 0);
    let base = out.len();
    out.push('.');
    part(&mut out, &raw[8..11], raw[12] & 0x10 != 0);
    if out.len() == base + 1 {
        out.pop();
    }
    out
}

/// A long name from its pieces in order, up to the first NUL. None when
/// it is empty or not valid UTF-16, so the short name stands instead.
pub(super) fn long(pieces: &[[u16; 13]]) -> Option<String> {
    let units = pieces.iter().flatten().copied().take_while(|&u| u != 0);
    let name: Result<String, _> = char::decode_utf16(units).collect();
    name.ok().filter(|n| !n.is_empty())
}

pub(super) fn same(a: &str, b: &str) -> bool {
    a.chars().flat_map(char::to_lowercase).eq(b.chars().flat_map(char::to_lowercase))
}
