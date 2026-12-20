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

//! Names written to a FAT directory: a long name checked as Windows checks
//! it, the 8.3 alias every long name needs beside it, made unique in its
//! directory as `BASE~N.EXT`, and the long-name entries that spell it.

use alloc::vec::Vec;

use super::super::name::checksum;

const ATTR_LONG: u8 = 0x0F;
/// 1980-01-01, the first date FAT can hold; the writer keeps no clock.
pub(super) const DATE: u16 = 0x0021;

/// A long name a FAT volume can hold.
pub(super) fn valid(name: &str) -> bool {
    let units = name.encode_utf16().count();
    (1..=255).contains(&units)
        && name != "."
        && name != ".."
        && !name.ends_with(['.', ' '])
        && !name.chars().any(|c| (c as u32) < 0x20 || "\"*/:<>?\\|".contains(c))
}

fn short_char(c: char) -> Option<u8> {
    match c {
        'a'..='z' => Some(c.to_ascii_uppercase() as u8),
        'A'..='Z' | '0'..='9' => Some(c as u8),
        '$' | '%' | '\'' | '-' | '_' | '@' | '~' | '`' | '!' | '(' | ')' | '{' | '}' | '^'
        | '#' | '&' => Some(c as u8),
        ' ' | '.' => None,
        _ => Some(b'_'),
    }
}

/// The alias of `name`, the first `BASE~N.EXT` that `taken` does not hold.
pub(super) fn alias(name: &str, taken: impl Fn(&[u8; 11]) -> bool) -> Option<[u8; 11]> {
    let (base, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i + 1..]),
        _ => (name, ""),
    };
    let base: Vec<u8> = base.chars().filter_map(short_char).collect();
    let ext: Vec<u8> = ext.chars().filter_map(short_char).take(3).collect();
    let base = if base.is_empty() { Vec::from(*b"_") } else { base };
    for n in 1..=999_999u32 {
        let tail = alloc::format!("~{n}");
        let keep = (8 - tail.len()).min(base.len());
        let mut s = [b' '; 11];
        s[..keep].copy_from_slice(&base[..keep]);
        s[keep..keep + tail.len()].copy_from_slice(tail.as_bytes());
        s[8..8 + ext.len()].copy_from_slice(&ext);
        if s[0] == 0xE5 {
            s[0] = 0x05;
        }
        if !taken(&s) {
            return Some(s);
        }
    }
    None
}

/// The long-name entries of `name` for the short name `short`, in the
/// order they lie on the disk: the last piece first.
pub(super) fn long_entries(name: &str, short: &[u8; 11]) -> Vec<[u8; 32]> {
    let units: Vec<u16> = name.encode_utf16().collect();
    let count = units.len().div_ceil(13);
    let sum = checksum(short);
    let at = [1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30];
    (1..=count)
        .rev()
        .map(|ord| {
            let mut e = [0u8; 32];
            e[0] = ord as u8 | if ord == count { 0x40 } else { 0 };
            e[11] = ATTR_LONG;
            e[13] = sum;
            for (k, &o) in at.iter().enumerate() {
                let i = (ord - 1) * 13 + k;
                let u = match i.cmp(&units.len()) {
                    core::cmp::Ordering::Less => units[i],
                    core::cmp::Ordering::Equal => 0,
                    core::cmp::Ordering::Greater => 0xFFFF,
                };
                e[o..o + 2].copy_from_slice(&u.to_le_bytes());
            }
            e
        })
        .collect()
}

/// The short entry: its name, a directory or a file, first cluster, size.
pub(super) fn short_entry(short: &[u8; 11], dir: bool, first: u32, size: u32) -> [u8; 32] {
    let mut e = [0u8; 32];
    e[..11].copy_from_slice(short);
    e[11] = if dir { 0x10 } else { 0x20 };
    for at in [16, 18, 24] {
        e[at..at + 2].copy_from_slice(&DATE.to_le_bytes());
    }
    e[20..22].copy_from_slice(&((first >> 16) as u16).to_le_bytes());
    e[26..28].copy_from_slice(&(first as u16).to_le_bytes());
    e[28..32].copy_from_slice(&size.to_le_bytes());
    e
}
