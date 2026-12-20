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

//! Inodes claimed and freed through the inode bitmap of their group, the
//! group counts (free, directories, never used) and the superblock total
//! kept with it. The reserved inodes below the first ordinary one are never
//! handed out.

use super::super::volume::Ext4;
use super::bitmap::{read_map, write_map, Map};
use super::meta::{count, desc, Meta};
use crate::{FsError, SectorsMut};

const INODE_UNINIT: u16 = 0x1;
const FIRST_INO: u32 = 11;

fn dirs(d: &mut super::meta::Desc, delta: i64) {
    let n = d.get(0x10, 0x30, 2).saturating_add_signed(delta);
    d.set(0x10, 0x30, 2, n);
}

/// A free inode, claimed; a directory when `dir`.
pub(super) fn claim<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &mut Meta,
    dir: bool,
) -> Result<u32, FsError> {
    let ipg = v.geo.inodes_per_group;
    for g in 0..v.geo.groups {
        let mut d = desc(v, g)?;
        if d.flags() & INODE_UNINIT != 0 || d.get(0x0E, 0x2E, 2) == 0 {
            continue;
        }
        let (at, mut map) = read_map(v, &d, Map::Inodes)?;
        let first = if g == 0 { FIRST_INO - 1 } else { 0 };
        let Some(bit) = (first..ipg).find(|&b| map[b as usize / 8] >> (b % 8) & 1 == 0) else {
            continue;
        };
        map[bit as usize / 8] |= 1 << (bit % 8);
        // Inodes past the never-used mark come before it now.
        let unused = d.get(0x1C, 0x32, 2);
        if (bit as u64) >= ipg as u64 - unused {
            d.set(0x1C, 0x32, 2, (ipg - bit - 1) as u64);
        }
        if dir {
            dirs(&mut d, 1);
        }
        write_map(v, m, &mut d, Map::Inodes, (at, &map), ipg, -1)?;
        count(m, 0x10, -1);
        return Ok(g * ipg + bit + 1);
    }
    Err(FsError::NoSpace)
}

/// Frees inode `ino`, a directory when `dir`.
pub(super) fn release<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &mut Meta,
    ino: u32,
    dir: bool,
) -> Result<(), FsError> {
    let ipg = v.geo.inodes_per_group;
    let (g, bit) = ((ino - 1) / ipg, (ino - 1) % ipg);
    let mut d = desc(v, g)?;
    let (at, mut map) = read_map(v, &d, Map::Inodes)?;
    map[bit as usize / 8] &= !(1 << (bit % 8));
    if dir {
        dirs(&mut d, -1);
    }
    write_map(v, m, &mut d, Map::Inodes, (at, &map), ipg, 1)?;
    count(m, 0x10, 1);
    Ok(())
}
