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

//! The boot region of an exFAT volume: the main boot sector read into byte
//! offsets, after the checksum sector (sector 11, the value repeated) has
//! been matched against sectors 0 to 10. A boot sector that names its
//! volume larger than the drive, or regions that overlap, is refused.

use alloc::vec;

use super::sum;
use crate::le::{u32_at, u64_at};
use crate::{read_at, FsError, Sectors};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    pub sector_bytes: u32,
    pub cluster_bytes: u32,
    pub fat_offset: u64,
    /// Where cluster 2, the first of the heap, starts.
    pub heap_offset: u64,
    pub clusters: u32,
    pub root: u32,
}

fn bad(what: &'static str) -> FsError {
    FsError::Corrupt(what)
}

pub(super) fn read<S: Sectors>(dev: &mut S) -> Result<Geometry, FsError> {
    let mut bs = [0u8; 512];
    dev.read(0, &mut bs)?;
    if &bs[3..11] != b"EXFAT   " || bs[11..64].iter().any(|&b| b != 0) {
        return Err(FsError::NotThisFs);
    }
    if bs[510] != 0x55 || bs[511] != 0xAA {
        return Err(FsError::NotThisFs);
    }
    let (sector_shift, cluster_shift) = (bs[108] as u32, bs[109] as u32);
    if !(9..=12).contains(&sector_shift) || sector_shift + cluster_shift > 25 {
        return Err(bad("exFAT sector or cluster size"));
    }
    let sector = 1u64 << sector_shift;
    let mut region = vec![0u8; 12 * sector as usize];
    read_at(dev, 0, &mut region)?;
    let want = sum::boot(&region[..11 * sector as usize]);
    let check = &region[11 * sector as usize..];
    if check.chunks_exact(4).any(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]) != want) {
        return Err(bad("exFAT boot checksum"));
    }
    let length = u64_at(&bs, 72);
    let (fat_at, fat_len) = (u32_at(&bs, 80) as u64, u32_at(&bs, 84) as u64);
    let (heap_at, clusters) = (u32_at(&bs, 88) as u64, u32_at(&bs, 92) as u64);
    let root = u32_at(&bs, 96);
    if length.checked_mul(sector).is_none_or(|b| b > dev.count() * 512) {
        return Err(bad("volume larger than its drive"));
    }
    let fats = bs[110] as u64;
    if fat_at < 24 || !(1..=2).contains(&fats) || fat_at + fats * fat_len > heap_at {
        return Err(bad("exFAT regions"));
    }
    if fat_len * sector < (clusters + 2) * 4 || clusters > 0xFFFF_FFF5 {
        return Err(bad("allocation table shorter than the clusters"));
    }
    if heap_at + (clusters << cluster_shift) > length {
        return Err(bad("cluster heap past the volume"));
    }
    if root < 2 || root as u64 > clusters + 1 {
        return Err(bad("root cluster"));
    }
    Ok(Geometry {
        sector_bytes: sector as u32,
        cluster_bytes: 1 << (sector_shift + cluster_shift),
        fat_offset: fat_at * sector,
        heap_offset: heap_at * sector,
        clusters: clusters as u32,
        root,
    })
}
