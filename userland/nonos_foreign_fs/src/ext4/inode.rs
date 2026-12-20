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

//! An inode found through its group descriptor and read: the type, size,
//! flags and the 60 bytes that hold its extent tree root.

use alloc::vec;

use super::csum;
use super::volume::Ext4;
use crate::le::{u16_at, u32_at};
use crate::{FsError, Sectors};

const S_IFMT: u16 = 0xF000;
const S_IFDIR: u16 = 0x4000;
const S_IFREG: u16 = 0x8000;
const EXTENTS_FL: u32 = 0x8_0000;

#[derive(Debug, Clone, Copy)]
pub(super) struct Inode {
    pub mode: u16,
    pub size: u64,
    pub flags: u32,
    pub root: [u8; 60],
    /// The seed of the checksums of the blocks it owns, when kept.
    pub seed: Option<u32>,
}

impl Inode {
    pub fn is_dir(&self) -> bool {
        self.mode & S_IFMT == S_IFDIR
    }

    pub fn is_file(&self) -> bool {
        self.mode & S_IFMT == S_IFREG
    }

    pub fn has_extents(&self) -> bool {
        self.flags & EXTENTS_FL != 0
    }
}

pub(super) fn read<S: Sectors>(v: &mut Ext4<S>, ino: u32) -> Result<Inode, FsError> {
    let g = v.geo;
    if ino == 0 || ino > g.inodes {
        return Err(FsError::Corrupt("inode number out of range"));
    }
    let group = ((ino - 1) / g.inodes_per_group) as u64;
    let index = ((ino - 1) % g.inodes_per_group) as u64;
    let block = g.block_bytes as u64;
    let mut desc = vec![0u8; g.desc_bytes as usize];
    let at = g.desc_block * block + group * g.desc_bytes as u64;
    v.bytes(at, &mut desc)?;
    if let Some(seed) = g.csum {
        csum::desc(seed, group as u32, &desc)?;
    }
    let hi = if g.desc_bytes >= 64 { u32_at(&desc, 40) as u64 } else { 0 };
    let table = u32_at(&desc, 8) as u64 | hi << 32;
    if table == 0 || table >= g.blocks {
        return Err(FsError::Corrupt("inode table out of range"));
    }
    let mut raw = vec![0u8; g.inode_bytes as usize];
    v.bytes(table * block + index * g.inode_bytes as u64, &mut raw)?;
    let seed = g.csum.map(|s| csum::inode_seed(s, ino, &raw));
    if let Some(s) = seed {
        csum::inode(s, &raw)?;
    }
    let mut root = [0u8; 60];
    root.copy_from_slice(&raw[40..100]);
    Ok(Inode {
        mode: u16_at(&raw, 0),
        size: u32_at(&raw, 4) as u64 | (u32_at(&raw, 108) as u64) << 32,
        flags: u32_at(&raw, 32),
        root,
        seed,
    })
}
