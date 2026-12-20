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

//! Writing the allocation table: one entry set in every copy of it, and
//! free clusters found by a scan from the start. The cached table sector is
//! dropped on each write, so the next read sees the new entry.

use alloc::vec::Vec;

use super::super::boot::Width;
use super::super::table::{link, Link};
use super::super::volume::Fat;
use super::layout::Layout;
use crate::{write_at, FsError, SectorsMut};

/// The value that ends a chain, for each width.
pub(super) fn end(width: Width) -> u32 {
    match width {
        Width::Fat12 => 0xFFF,
        Width::Fat16 => 0xFFFF,
        Width::Fat32 => 0x0FFF_FFFF,
    }
}

/// Sets the entry of `cluster` to `value` in every FAT copy.
pub(super) fn set<S: SectorsMut>(
    fat: &mut Fat<S>,
    lay: &Layout,
    cluster: u32,
    value: u32,
) -> Result<(), FsError> {
    let g = fat.geo;
    let n = cluster as u64;
    for copy in 0..lay.fats as u64 {
        let base = g.fat_offset + copy * g.fat_bytes;
        let (dev, cache) = fat.parts();
        *cache = None;
        match g.width {
            Width::Fat12 => {
                let at = base + n + n / 2;
                let mut b = [0u8; 2];
                crate::read_at(dev, at, &mut b)?;
                let old = u16::from_le_bytes(b);
                let v = (value & 0xFFF) as u16;
                let new = if n % 2 == 1 { (old & 0x000F) | (v << 4) } else { (old & 0xF000) | v };
                write_at(dev, at, &new.to_le_bytes())?;
            }
            Width::Fat16 => write_at(dev, base + n * 2, &(value as u16).to_le_bytes())?,
            Width::Fat32 => {
                let at = base + n * 4;
                let mut b = [0u8; 4];
                crate::read_at(dev, at, &mut b)?;
                // The top four bits are reserved and kept as they were.
                let keep = u32::from_le_bytes(b) & 0xF000_0000;
                write_at(dev, at, &(keep | (value & 0x0FFF_FFFF)).to_le_bytes())?;
            }
        }
    }
    Ok(())
}

/// `count` free clusters, lowest first, or NoSpace.
pub(super) fn free<S: SectorsMut>(fat: &mut Fat<S>, count: usize) -> Result<Vec<u32>, FsError> {
    let mut out = Vec::with_capacity(count);
    let top = fat.geo.clusters + 1;
    let mut c = 2;
    while out.len() < count {
        if c > top {
            return Err(FsError::NoSpace);
        }
        if link(fat, c)? == Link::Free {
            out.push(c);
        }
        c += 1;
    }
    Ok(out)
}

/// Links `clusters` into one chain, the last ending it. Written from the
/// end back, so no entry ever points at a cluster not yet claimed.
pub(super) fn chain<S: SectorsMut>(
    fat: &mut Fat<S>,
    lay: &Layout,
    clusters: &[u32],
) -> Result<(), FsError> {
    let stop = end(fat.geo.width);
    for (i, &c) in clusters.iter().enumerate().rev() {
        let next = clusters.get(i + 1).copied().unwrap_or(stop);
        set(fat, lay, c, next)?;
    }
    Ok(())
}
