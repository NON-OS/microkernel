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

//! Blocks claimed and freed through the block bitmaps of their groups: the
//! bit, then the free count and bitmap checksum of the group, then the
//! total of the superblock. A group whose bitmap was never written
//! (BLOCK_UNINIT) is passed over: its bitmap would have to be made first,
//! and the writer does not.

use alloc::vec::Vec;

use super::super::volume::Ext4;
use super::bitmap::{read_map, write_map, Map};
use super::meta::{count, desc, Meta};
use crate::{FsError, SectorsMut};

const BLOCK_UNINIT: u16 = 0x2;

/// The blocks group `g` holds, the last group being short.
fn group_blocks<S: SectorsMut>(v: &Ext4<S>, g: u32) -> u64 {
    let geo = v.geo;
    let start = geo.first_data + g as u64 * geo.blocks_per_group as u64;
    (geo.blocks - start).min(geo.blocks_per_group as u64)
}

/// `n` free blocks, lowest first, claimed.
pub(super) fn blocks<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &mut Meta,
    n: usize,
) -> Result<Vec<u64>, FsError> {
    let mut out = Vec::with_capacity(n);
    let bpg = v.geo.blocks_per_group;
    for g in 0..v.geo.groups {
        if out.len() == n {
            break;
        }
        let mut d = desc(v, g)?;
        if d.flags() & BLOCK_UNINIT != 0 {
            continue;
        }
        let (at, mut map) = read_map(v, &d, Map::Blocks)?;
        let before = out.len();
        for bit in 0..group_blocks(v, g) as usize {
            if out.len() == n {
                break;
            }
            if map[bit / 8] >> (bit % 8) & 1 == 0 {
                map[bit / 8] |= 1 << (bit % 8);
                out.push(v.geo.first_data + g as u64 * bpg as u64 + bit as u64);
            }
        }
        let took = (out.len() - before) as i64;
        if took > 0 {
            write_map(v, m, &mut d, Map::Blocks, (at, &map), bpg, -took)?;
            count(m, 0x0C, -took);
        }
    }
    if out.len() < n {
        free_blocks(v, m, &out)?;
        return Err(FsError::NoSpace);
    }
    Ok(out)
}

/// Frees `list`, each block back in its group.
pub(super) fn free_blocks<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &mut Meta,
    list: &[u64],
) -> Result<(), FsError> {
    let bpg = v.geo.blocks_per_group as u64;
    let mut groups: Vec<u32> =
        list.iter().map(|&b| ((b - v.geo.first_data) / bpg) as u32).collect();
    groups.sort_unstable();
    groups.dedup();
    for g in groups {
        let mut d = desc(v, g)?;
        let (at, mut map) = read_map(v, &d, Map::Blocks)?;
        let mut freed = 0;
        for &b in list.iter().filter(|&&b| (b - v.geo.first_data) / bpg == g as u64) {
            let bit = ((b - v.geo.first_data) % bpg) as usize;
            if map[bit / 8] >> (bit % 8) & 1 == 1 {
                map[bit / 8] &= !(1 << (bit % 8));
                freed += 1;
            }
        }
        write_map(v, m, &mut d, Map::Blocks, (at, &map), bpg as u32, freed)?;
        count(m, 0x0C, freed);
    }
    Ok(())
}
