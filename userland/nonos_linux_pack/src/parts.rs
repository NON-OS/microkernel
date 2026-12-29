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

//! The record that names every part of a package laid down in several
//! packs (split.rs): the package's name, and for each part in order the
//! BLAKE3 of its index and its length. This machine mints a trailer over
//! it once the last part is in, so until then no part is served; and a part
//! missing, swapped, out of its place or there twice refuses the whole.
//!
//! `magic "NONOSPR1" | count u16 | name_len u16 | 0 u32 | name | count x (digest[32] | len u64)`

use alloc::vec::Vec;

use crate::format::{u16_at, u64_at, MAX_PACK, NAME_MAX};
use crate::split::MAX_PARTS;

pub const PARTS_MAGIC: [u8; 8] = *b"NONOSPR1";
const HEAD: usize = 16;
const ONE: usize = 32 + 8;

/// One part as the record names it, and as a reader finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// The BLAKE3 of the part's index, its head up to its data.
    pub digest: [u8; 32],
    /// The part pack's length.
    pub len: u64,
}

/// A package name a record holds: plain, and none a part name is cut from.
fn named(name: &[u8]) -> bool {
    (1..=NAME_MAX).contains(&name.len()) && !name.iter().any(|b| matches!(b, b'/' | b'~' | 0))
}

/// The record of package `name` laid down as `parts`, in order; None when
/// it is no package of parts: fewer than two, more than MAX_PARTS, or a
/// name a record cannot hold.
pub fn encode(name: &[u8], parts: &[Part]) -> Option<Vec<u8>> {
    if !named(name) || !(2..=MAX_PARTS).contains(&parts.len()) {
        return None;
    }
    let mut out = Vec::with_capacity(HEAD + name.len() + parts.len() * ONE);
    out.extend_from_slice(&PARTS_MAGIC);
    out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(name);
    for p in parts {
        out.extend_from_slice(&p.digest);
        out.extend_from_slice(&p.len.to_le_bytes());
    }
    Some(out)
}

/// The name and parts of a record `encode` wrote, or None for any other
/// bytes.
pub fn decode(b: &[u8]) -> Option<(&[u8], Vec<Part>)> {
    if b.len() < HEAD || b[..8] != PARTS_MAGIC || b[12..16] != [0; 4] {
        return None;
    }
    let (count, name_len) = (usize::from(u16_at(b, 8)), usize::from(u16_at(b, 10)));
    let name = b.get(HEAD..HEAD + name_len)?;
    let rest = &b[HEAD + name_len..];
    if !named(name) || !(2..=MAX_PARTS).contains(&count) || rest.len() != count * ONE {
        return None;
    }
    let parts: Vec<Part> = rest
        .chunks_exact(ONE)
        .map(|c| {
            let mut digest = [0u8; 32];
            digest.copy_from_slice(&c[..32]);
            Part { digest, len: u64_at(c, 32) }
        })
        .collect();
    parts.iter().all(|p| p.len > 0 && p.len <= MAX_PACK as u64).then_some((name, parts))
}

/// Whether `found`, each a part's number (from 1) and what it is, are the
/// parts `record` names for package `name`: every number once, each the
/// part the record names in its place, and nothing more.
pub fn whole(record: &[u8], name: &[u8], found: &[(usize, Part)]) -> bool {
    let Some((named, parts)) = decode(record) else { return false };
    if named != name || found.len() != parts.len() {
        return false;
    }
    let mut seen = alloc::vec![false; parts.len()];
    for (n, part) in found {
        let Some(slot) = n.checked_sub(1).filter(|i| *i < parts.len()) else { return false };
        if seen[slot] || parts[slot] != *part {
            return false;
        }
        seen[slot] = true;
    }
    true
}
