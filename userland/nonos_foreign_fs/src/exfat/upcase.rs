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

//! The up-case table of an exFAT volume: names are compared, and hashed for
//! their Stream entry, in the upper case it gives each UTF-16 unit, as the
//! volume that wrote them did. The table is read once, unpacked, and
//! checked against the checksum of its entry.

use alloc::vec;
use alloc::vec::Vec;

use super::chain::clusters;
use super::special::scan;
use super::volume::ExFat;
use crate::{FsError, Sectors};

/// The up-case table of the specification is 5,836 bytes compressed; a
/// table of more than 128 KiB maps more than every UTF-16 unit.
const MOST: u64 = 128 << 10;

pub(super) struct Upcase(Vec<u16>);

impl Upcase {
    pub fn up(&self, u: u16) -> u16 {
        self.0.get(u as usize).copied().unwrap_or(u)
    }

    /// Whether two names are one name on this volume.
    pub fn same(&self, a: &str, b: &str) -> bool {
        a.encode_utf16().map(|u| self.up(u)).eq(b.encode_utf16().map(|u| self.up(u)))
    }

    /// The name hash a Stream entry carries, over the name in upper case.
    pub fn hash(&self, name: &str) -> u16 {
        name.encode_utf16()
            .map(|u| self.up(u))
            .flat_map(u16::to_le_bytes)
            .fold(0u16, |h, b| h.rotate_right(1).wrapping_add(b as u16))
    }
}

fn bad(what: &'static str) -> FsError {
    FsError::Corrupt(what)
}

/// The table of the volume, read from where its root entry points.
pub(super) fn load<S: Sectors>(v: &mut ExFat<S>) -> Result<Upcase, FsError> {
    let (first, len, sum) = scan(v)?.upcase.ok_or(bad("no up-case table"))?;
    if len == 0 || len > MOST || len % 2 != 0 {
        return Err(bad("up-case table"));
    }
    let cl = v.geo.cluster_bytes as usize;
    let run = clusters(v, first, len.div_ceil(cl as u64) as usize, false, true)?;
    let mut raw = vec![0u8; run.len() * cl];
    for (i, c) in run.iter().enumerate() {
        v.bytes(v.cluster_offset(*c), &mut raw[i * cl..(i + 1) * cl])?;
    }
    raw.truncate(len as usize);
    if raw.iter().fold(0u32, |s, &b| s.rotate_right(1).wrapping_add(b as u32)) != sum {
        return Err(bad("up-case table checksum"));
    }
    Ok(Upcase(expand(&raw)))
}

/// The table unpacked: a unit 0xFFFF and a count stand for that many units
/// that are their own upper case.
fn expand(raw: &[u8]) -> Vec<u16> {
    let units: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < units.len() && out.len() < 0x1_0000 {
        if units[i] == 0xFFFF && i + 1 < units.len() {
            let n = units[i + 1] as usize;
            out.extend((out.len()..(out.len() + n).min(0x1_0000)).map(|u| u as u16));
            i += 2;
        } else {
            out.push(units[i]);
            i += 1;
        }
    }
    out
}
