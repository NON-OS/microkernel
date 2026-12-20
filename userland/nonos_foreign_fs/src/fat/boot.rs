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

//! The boot sector of a FAT volume read into the numbers the rest needs, in
//! bytes from the start of the volume. The width comes from the count of
//! data clusters, as the specification says, never from the label text.

use crate::le::{u16_at, u32_at};
use crate::FsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    Fat12,
    Fat16,
    Fat32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    /// FAT12 and FAT16: a fixed region of 32-byte entries.
    Fixed { offset: u64, entries: u32 },
    /// FAT32: a cluster chain like any directory.
    Chain(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    pub width: Width,
    pub cluster_bytes: u32,
    pub fat_offset: u64,
    pub fat_bytes: u64,
    pub root: Root,
    /// Where cluster 2, the first data cluster, starts.
    pub data_offset: u64,
    /// Data clusters; the highest cluster number is `clusters + 1`.
    pub clusters: u32,
}

fn bad(what: &'static str) -> FsError {
    FsError::Corrupt(what)
}

/// `bytes` is the size of the drive or partition the volume is on.
pub fn parse(bs: &[u8; 512], bytes: u64) -> Result<Geometry, FsError> {
    if bs[510] != 0x55 || bs[511] != 0xAA {
        return Err(FsError::NotThisFs);
    }
    let sector = u16_at(bs, 11) as u64;
    let per_cluster = bs[13] as u64;
    if !matches!(sector, 512 | 1024 | 2048 | 4096) || !per_cluster.is_power_of_two() {
        return Err(FsError::NotThisFs);
    }
    let reserved = u16_at(bs, 14) as u64;
    let fats = bs[16] as u64;
    let root_entries = u16_at(bs, 17) as u64;
    let total = match u16_at(bs, 19) {
        0 => u32_at(bs, 32) as u64,
        n => n as u64,
    };
    let fat_sectors = match u16_at(bs, 22) {
        0 => u32_at(bs, 36) as u64,
        n => n as u64,
    };
    if reserved == 0 || !(1..=4).contains(&fats) || fat_sectors == 0 {
        return Err(bad("boot sector"));
    }
    if total * sector > bytes {
        return Err(bad("volume larger than its drive"));
    }
    let root_sectors = (root_entries * 32).div_ceil(sector);
    let meta = reserved + fats * fat_sectors + root_sectors;
    let data = total.checked_sub(meta).ok_or(bad("no data region"))?;
    let clusters = data / per_cluster;
    let width = match clusters {
        0..=4084 => Width::Fat12,
        4085..=65524 => Width::Fat16,
        _ => Width::Fat32,
    };
    let bits = match width {
        Width::Fat12 => 12,
        Width::Fat16 => 16,
        Width::Fat32 => 32,
    };
    let fat_bytes = fat_sectors * sector;
    if fat_bytes * 8 / bits < clusters + 2 || clusters > 0x0FFF_FFF5 {
        return Err(bad("allocation table shorter than the clusters"));
    }
    let root = match width {
        Width::Fat32 if root_entries == 0 && u16_at(bs, 22) == 0 => {
            let first = u32_at(bs, 44) & 0x0FFF_FFFF;
            if first < 2 || first as u64 > clusters + 1 {
                return Err(bad("root cluster"));
            }
            Root::Chain(first)
        }
        Width::Fat32 => return Err(bad("FAT32 with a fixed root")),
        _ if root_entries == 0 => return Err(bad("no root directory")),
        _ => Root::Fixed {
            offset: (reserved + fats * fat_sectors) * sector,
            entries: root_entries as u32,
        },
    };
    Ok(Geometry {
        width,
        cluster_bytes: (per_cluster * sector) as u32,
        fat_offset: reserved * sector,
        fat_bytes,
        root,
        data_offset: meta * sector,
        clusters: clusters as u32,
    })
}
