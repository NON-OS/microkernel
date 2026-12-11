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

//! The manifest: per line, the file name of a blob as linux-firmware amdgpu/
//! directory has it, a space, and its SHA-256 in 64 lowercase hex digits.
//! Lines starting with '#' and empty lines are skipped.

use super::error::ManifestError;

pub const NAME_MAX: usize = 48;
pub const ENTRIES_MAX: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    name: [u8; NAME_MAX],
    len: usize,
    pub digest: [u8; 32],
}

impl Entry {
    pub fn name(&self) -> &[u8] {
        &self.name[..self.len]
    }
}

pub struct Manifest {
    entries: [Entry; ENTRIES_MAX],
    len: usize,
}

fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

fn entry(text: &[u8], line: usize) -> Result<Entry, ManifestError> {
    let space = text.iter().position(|c| *c == b' ').ok_or(ManifestError::NoSpace { line })?;
    let (name, rest) = (&text[..space], &text[space + 1..]);
    let allowed = |c: &u8| matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.');
    if name.is_empty() || !name.iter().all(allowed) {
        return Err(ManifestError::BadName { line });
    }
    if name.len() > NAME_MAX {
        return Err(ManifestError::NameTooLong { line });
    }
    if rest.len() > 64 && rest[..64].iter().all(|c| nibble(*c).is_some()) {
        return Err(ManifestError::TrailingText { line });
    }
    if rest.len() != 64 {
        return Err(ManifestError::BadDigest { line });
    }
    let mut e = Entry { name: [0; NAME_MAX], len: name.len(), digest: [0; 32] };
    e.name[..name.len()].copy_from_slice(name);
    for (i, pair) in rest.chunks_exact(2).enumerate() {
        match (nibble(pair[0]), nibble(pair[1])) {
            (Some(hi), Some(lo)) => e.digest[i] = hi << 4 | lo,
            _ => return Err(ManifestError::BadDigest { line }),
        }
    }
    Ok(e)
}

impl Manifest {
    pub fn parse(src: &[u8]) -> Result<Manifest, ManifestError> {
        const EMPTY: Entry = Entry { name: [0; NAME_MAX], len: 0, digest: [0; 32] };
        let mut m = Manifest { entries: [EMPTY; ENTRIES_MAX], len: 0 };
        for (i, text) in src.split(|c| *c == b'\n').enumerate() {
            let line = i + 1;
            if text.is_empty() || text[0] == b'#' {
                continue;
            }
            let e = entry(text, line)?;
            if m.find(e.name()).is_some() {
                return Err(ManifestError::Duplicate { line });
            }
            if m.len == ENTRIES_MAX {
                return Err(ManifestError::TooMany { line });
            }
            m.entries[m.len] = e;
            m.len += 1;
        }
        Ok(m)
    }

    /// The manifest this crate ships, data/firmware_manifest.txt.
    pub fn shipped() -> Result<Manifest, ManifestError> {
        Manifest::parse(include_bytes!("../../data/firmware_manifest.txt"))
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries[..self.len]
    }

    pub fn find(&self, name: &[u8]) -> Option<&Entry> {
        self.entries().iter().find(|e| e.name() == name)
    }
}
