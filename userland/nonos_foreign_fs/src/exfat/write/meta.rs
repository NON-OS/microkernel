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

//! What the writer needs beyond what a reader does: where the allocation
//! bitmap lies, how many copies of the table to keep equal, and the up-case
//! table, which every new name is hashed through. All three are found once,
//! from the boot sector and the root directory.

use alloc::vec;
use alloc::vec::Vec;

use super::super::chain::clusters;
use super::super::volume::ExFat;
use crate::le::{u32_at, u64_at};
use crate::{FsError, Sectors};

const BITMAP: u8 = 0x81;
const UPCASE: u8 = 0x82;
/// The up-case table of the specification is 5,836 bytes compressed; a
/// table of more than 128 KiB maps more than every UTF-16 unit.
const MOST_UPCASE: u64 = 128 << 10;

pub(super) struct Meta {
    pub bitmap_at: u64,
    pub fats: u32,
    pub fat_bytes: u64,
    /// The upper case of each UTF-16 unit, for every unit the table names.
    pub upcase: Vec<u16>,
}

fn bad(what: &'static str) -> FsError {
    FsError::Corrupt(what)
}

pub(super) fn meta<S: Sectors>(v: &mut ExFat<S>) -> Result<Meta, FsError> {
    let mut bs = [0u8; 512];
    v.bytes(0, &mut bs)?;
    let fat_bytes = u32_at(&bs, 84) as u64 * v.geo.sector_bytes as u64;
    let cl = v.geo.cluster_bytes as usize;
    let root = clusters(v, v.geo.root, (256 << 20) / cl, false, false)?;
    let (mut bitmap, mut upcase) = (None, None);
    'scan: for c in root {
        let mut buf = vec![0u8; cl];
        v.bytes(v.cluster_offset(c), &mut buf)?;
        for e in buf.chunks_exact(32) {
            match e[0] {
                0 => break 'scan,
                BITMAP if e[1] & 1 == 0 => bitmap = Some((u32_at(e, 20), u64_at(e, 24))),
                UPCASE => upcase = Some((u32_at(e, 20), u64_at(e, 24))),
                _ => {}
            }
        }
    }
    let (bc, blen) = bitmap.ok_or(bad("no allocation bitmap"))?;
    if blen * 8 < v.geo.clusters as u64 || bc < 2 || bc > v.geo.clusters + 1 {
        return Err(bad("allocation bitmap"));
    }
    let (uc, ulen) = upcase.ok_or(bad("no up-case table"))?;
    if ulen == 0 || ulen > MOST_UPCASE || ulen % 2 != 0 {
        return Err(bad("up-case table"));
    }
    let run = clusters(v, uc, ulen.div_ceil(cl as u64) as usize, false, true)?;
    let mut raw = vec![0u8; run.len() * cl];
    for (i, c) in run.iter().enumerate() {
        v.bytes(v.cluster_offset(*c), &mut raw[i * cl..(i + 1) * cl])?;
    }
    raw.truncate(ulen as usize);
    Ok(Meta {
        bitmap_at: v.cluster_offset(bc),
        fats: bs[110] as u32,
        fat_bytes,
        upcase: expand(&raw),
    })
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

impl Meta {
    pub fn up(&self, u: u16) -> u16 {
        self.upcase.get(u as usize).copied().unwrap_or(u)
    }

    /// The name hash a Stream entry carries, over the name in upper case.
    pub fn hash(&self, name: &str) -> u16 {
        name.encode_utf16()
            .map(|u| self.up(u))
            .flat_map(u16::to_le_bytes)
            .fold(0u16, |h, b| h.rotate_right(1).wrapping_add(b as u16))
    }
}
