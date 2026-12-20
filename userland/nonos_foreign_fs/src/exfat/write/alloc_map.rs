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

//! Clusters claimed and freed: a bit each in the allocation bitmap, which is
//! what says a cluster is in use on exFAT, and an entry in every copy of the
//! table when the cluster is part of a chain.

use alloc::vec::Vec;

use super::super::volume::ExFat;
use super::meta::Meta;
use crate::{write_at, FsError, SectorsMut};

pub(super) const END: u32 = 0xFFFF_FFFF;

fn bit<S: SectorsMut>(v: &mut ExFat<S>, m: &Meta, c: u32) -> Result<(u64, u8), FsError> {
    let n = (c - 2) as u64;
    let mut b = [0u8; 1];
    v.bytes(m.bitmap_at + n / 8, &mut b)?;
    Ok((m.bitmap_at + n / 8, b[0]))
}

/// `count` free clusters, lowest first, or NoSpace.
pub(super) fn free<S: SectorsMut>(
    v: &mut ExFat<S>,
    m: &Meta,
    count: usize,
) -> Result<Vec<u32>, FsError> {
    let mut out = Vec::with_capacity(count);
    let mut c = 2;
    while out.len() < count {
        if c > v.geo.clusters + 1 {
            return Err(FsError::NoSpace);
        }
        let (_, byte) = bit(v, m, c)?;
        if byte >> ((c - 2) % 8) & 1 == 0 {
            out.push(c);
        }
        c += 1;
    }
    Ok(out)
}

/// Marks `c` in use or free in the bitmap.
pub(super) fn mark<S: SectorsMut>(
    v: &mut ExFat<S>,
    m: &Meta,
    c: u32,
    used: bool,
) -> Result<(), FsError> {
    let (at, byte) = bit(v, m, c)?;
    let mask = 1u8 << ((c - 2) % 8);
    let new = if used { byte | mask } else { byte & !mask };
    write_at(v.dev_mut(), at, &[new])
}

/// Sets the table entry of `c` to `value` in every copy of the table.
pub(super) fn link<S: SectorsMut>(
    v: &mut ExFat<S>,
    m: &Meta,
    c: u32,
    value: u32,
) -> Result<(), FsError> {
    for copy in 0..m.fats as u64 {
        let at = v.geo.fat_offset + copy * m.fat_bytes + c as u64 * 4;
        v.forget_table();
        write_at(v.dev_mut(), at, &value.to_le_bytes())?;
    }
    Ok(())
}

/// Claims `clusters` as one chain: bits set, then links from the end back.
pub(super) fn claim<S: SectorsMut>(
    v: &mut ExFat<S>,
    m: &Meta,
    clusters: &[u32],
) -> Result<(), FsError> {
    for &c in clusters {
        mark(v, m, c, true)?;
    }
    for (i, &c) in clusters.iter().enumerate().rev() {
        link(v, m, c, clusters.get(i + 1).copied().unwrap_or(END))?;
    }
    Ok(())
}
