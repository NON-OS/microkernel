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

//! The superblock, 1024 bytes in, read into the numbers the rest needs. A
//! feature that changes how a structure must be read, and that this reader
//! does not follow, refuses the volume rather than misread it.

use crate::le::{u16_at, u32_at};
use crate::{read_at, FsError, Sectors};

const MAGIC: u16 = 0xEF53;
/// incompat: filetype, recover, extents, 64bit, mmp, flex_bg, ea_inode,
/// csum_seed, largedir, casefold. Every one leaves the structures read here
/// as they are, or only adds to them.
const INCOMPAT_KNOWN: u32 =
    0x2 | 0x4 | 0x40 | 0x80 | 0x100 | 0x200 | 0x400 | 0x2000 | 0x4000 | 0x2_0000;
const INCOMPAT_64BIT: u32 = 0x80;
const RO_BIGALLOC: u32 = 0x200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    pub block_bytes: u32,
    pub blocks: u64,
    pub first_data: u64,
    pub blocks_per_group: u32,
    pub groups: u32,
    pub inodes_per_group: u32,
    pub inode_bytes: u32,
    pub inodes: u32,
    pub desc_bytes: u32,
    /// The block the group descriptors start in.
    pub desc_block: u64,
    /// The seed of the metadata checksums, when the volume keeps them.
    pub csum: Option<u32>,
}

fn bad(what: &'static str) -> FsError {
    FsError::Corrupt(what)
}

pub(super) fn read<S: Sectors>(dev: &mut S) -> Result<Geometry, FsError> {
    let mut sb = [0u8; 1024];
    read_at(dev, 1024, &mut sb)?;
    if u16_at(&sb, 56) != MAGIC {
        return Err(FsError::NotThisFs);
    }
    let csum = super::csum::superblock(&sb)?;
    let incompat = u32_at(&sb, 96);
    if incompat & 0x10 != 0 {
        return Err(FsError::Refused("an ext4 volume with meta_bg groups"));
    }
    if incompat & 0x8000 != 0 {
        return Err(FsError::Refused("an ext4 volume with inline data"));
    }
    if incompat & 0x1_0000 != 0 {
        return Err(FsError::Refused("an encrypted ext4 volume"));
    }
    if incompat & !INCOMPAT_KNOWN != 0 {
        return Err(FsError::Refused("an ext4 feature NONOS does not know"));
    }
    if u32_at(&sb, 100) & RO_BIGALLOC != 0 {
        return Err(FsError::Refused("an ext4 volume with bigalloc clusters"));
    }
    let log = u32_at(&sb, 24);
    if log > 6 {
        return Err(bad("ext4 block size"));
    }
    let block = 1024u64 << log;
    let wide = incompat & INCOMPAT_64BIT != 0;
    let hi = if wide { u32_at(&sb, 336) as u64 } else { 0 };
    let blocks = u32_at(&sb, 4) as u64 | hi << 32;
    let first = u32_at(&sb, 20) as u64;
    let per_group = u32_at(&sb, 32) as u64;
    let inodes_per_group = u32_at(&sb, 40);
    let inode_bytes = if u32_at(&sb, 76) == 0 { 128 } else { u16_at(&sb, 88) as u32 };
    let desc_bytes = if wide { u16_at(&sb, 254) as u32 } else { 32 };
    if blocks.checked_mul(block).is_none_or(|b| b > dev.count() * 512) {
        return Err(bad("volume larger than its drive"));
    }
    if per_group == 0 || per_group > 8 * block || first != (block == 1024) as u64 {
        return Err(bad("ext4 block groups"));
    }
    if inodes_per_group == 0 || inodes_per_group as u64 > 8 * block {
        return Err(bad("ext4 inodes per group"));
    }
    let inode_ok = inode_bytes.is_power_of_two() && (128..=block as u32).contains(&inode_bytes);
    if !inode_ok || !desc_bytes.is_power_of_two() || !(32..=1024).contains(&desc_bytes) {
        return Err(bad("ext4 inode or descriptor size"));
    }
    let groups = (blocks - first).div_ceil(per_group);
    let inodes = u32_at(&sb, 0);
    if groups == 0 || groups * inodes_per_group as u64 != inodes as u64 {
        return Err(bad("ext4 inode count"));
    }
    Ok(Geometry {
        block_bytes: block as u32,
        blocks,
        first_data: first,
        blocks_per_group: per_group as u32,
        groups: groups as u32,
        inodes_per_group,
        inode_bytes,
        inodes,
        desc_bytes,
        desc_block: first + 1,
        csum,
    })
}
