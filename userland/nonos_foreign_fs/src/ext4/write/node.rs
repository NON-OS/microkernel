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

//! Inodes as the writer changes them: found through their group, and
//! written back whole with their checksum made again (a new one is built in
//! fresh.rs). An inode is written in one piece, so it
//! reaches the disk as it was or as it is now.

use alloc::vec;
use alloc::vec::Vec;

use super::super::csum::{inode_seed, inode_sum, wide};
use super::super::volume::Ext4;
use super::meta::{desc, Meta};
use crate::{write_at, FsError, Sectors, SectorsMut};

pub(super) const S_IFDIR: u16 = 0x4000;
pub(super) const S_IFREG: u16 = 0x8000;

/// Where inode `ino` lies.
pub(super) fn at<S: Sectors>(v: &mut Ext4<S>, ino: u32) -> Result<u64, FsError> {
    let g = v.geo;
    if ino == 0 || ino > g.inodes {
        return Err(FsError::Corrupt("inode number out of range"));
    }
    let d = desc(v, (ino - 1) / g.inodes_per_group)?;
    let table = d.get(0x08, 0x28, 4);
    if table == 0 || table >= g.blocks {
        return Err(FsError::Corrupt("inode table out of range"));
    }
    let index = ((ino - 1) % g.inodes_per_group) as u64;
    Ok(table * g.block_bytes as u64 + index * g.inode_bytes as u64)
}

pub(super) fn read<S: Sectors>(v: &mut Ext4<S>, ino: u32) -> Result<Vec<u8>, FsError> {
    let mut raw = vec![0u8; v.geo.inode_bytes as usize];
    let at = at(v, ino)?;
    v.bytes(at, &mut raw)?;
    Ok(raw)
}

/// Writes `raw` as inode `ino`, its checksum made again first.
pub(super) fn write<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &Meta,
    ino: u32,
    raw: &mut [u8],
) -> Result<(), FsError> {
    if let Some(seed) = m.seed {
        let sum = inode_sum(inode_seed(seed, ino, raw), raw);
        raw[0x7C..0x7E].copy_from_slice(&(sum as u16).to_le_bytes());
        if wide(raw) {
            raw[0x82..0x84].copy_from_slice(&((sum >> 16) as u16).to_le_bytes());
        }
    }
    let at = at(v, ino)?;
    write_at(v.dev_mut(), at, raw)
}

pub(super) fn links(raw: &[u8]) -> u16 {
    u16::from_le_bytes([raw[0x1A], raw[0x1B]])
}

pub(super) fn set_links(raw: &mut [u8], n: u16) {
    raw[0x1A..0x1C].copy_from_slice(&n.to_le_bytes());
}

/// Adds `delta` to the links of directory `ino`, as a name made or taken
/// under it changes its `..` count.
pub(super) fn add_links<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &Meta,
    ino: u32,
    delta: i16,
) -> Result<(), FsError> {
    let mut raw = read(v, ino)?;
    let n = links(&raw).saturating_add_signed(delta);
    set_links(&mut raw, n);
    write(v, m, ino, &mut raw)
}
