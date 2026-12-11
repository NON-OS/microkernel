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

//! The firmware manifest limits, records and field rules
//! (firmware_manifest.rs).

pub const MANIFEST_MAX: usize = 4096;
pub const FILES_MAX: usize = 16;
pub const NAME_MAX: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The manifest itself is out of form, at this line (1 the first).
    Manifest(usize),
    /// The file is not in the manifest.
    NotListed,
    Size {
        want: u64,
        got: u64,
    },
    Hash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    pub sha256: [u8; 32],
    pub size: u64,
    pub name: &'a str,
}

pub(super) fn hex32(s: &str) -> Option<[u8; 32]> {
    let b = s.as_bytes();
    if b.len() != 64 {
        return None;
    }
    let nib = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = nib(b[2 * i])? << 4 | nib(b[2 * i + 1])?;
    }
    Some(out)
}

pub(super) fn name_ok(n: &str) -> bool {
    let ok = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(&c);
    !n.is_empty() && n.len() <= NAME_MAX && n.bytes().all(ok) && n != "." && n != ".."
}

pub(super) fn word_ok(w: &str) -> bool {
    !w.is_empty() && w.len() <= 32 && w.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.')
}
