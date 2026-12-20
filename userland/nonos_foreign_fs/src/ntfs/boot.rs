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

//! The NTFS boot sector read into byte sizes: sector, cluster, MFT record
//! and index record. The two record sizes are stored as clusters, or, when
//! the byte is negative, as a power of two in bytes.

use crate::le::{u16_at, u64_at};
use crate::{FsError, Sectors};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    pub sector_bytes: u32,
    pub cluster_bytes: u32,
    pub clusters: u64,
    pub mft_lcn: u64,
    pub record_bytes: u32,
    pub index_bytes: u32,
}

fn size(raw: u8, cluster: u64) -> Option<u64> {
    match raw as i8 {
        n @ 1..=127 => Some(n as u64 * cluster),
        n @ -31..=-9 => Some(1 << -(n as i32)),
        _ => None,
    }
}

pub(super) fn read<S: Sectors>(dev: &mut S) -> Result<Geometry, FsError> {
    let mut bs = [0u8; 512];
    dev.read(0, &mut bs)?;
    if &bs[3..11] != b"NTFS    " || bs[510] != 0x55 || bs[511] != 0xAA {
        return Err(FsError::NotThisFs);
    }
    let sector = u16_at(&bs, 11) as u64;
    let per = match bs[13] {
        n @ 0x01..=0x80 => n as u64,
        n @ 0xF4..=0xFF => 1 << (256 - n as u32),
        _ => 0,
    };
    if !matches!(sector, 512 | 1024 | 2048 | 4096) || !per.is_power_of_two() {
        return Err(FsError::Corrupt("NTFS sector or cluster size"));
    }
    let cluster = sector * per;
    if cluster > 2 << 20 {
        return Err(FsError::Corrupt("NTFS cluster size"));
    }
    let sectors = u64_at(&bs, 40);
    if sectors.checked_mul(sector).is_none_or(|b| b > dev.count() * 512) {
        return Err(FsError::Corrupt("volume larger than its drive"));
    }
    let clusters = sectors * sector / cluster;
    let mft_lcn = u64_at(&bs, 48);
    let record = size(bs[64], cluster).ok_or(FsError::Corrupt("NTFS record size"))?;
    let index = size(bs[68], cluster).ok_or(FsError::Corrupt("NTFS index size"))?;
    if !(512..=65536).contains(&record) || record % sector != 0 || !record.is_power_of_two() {
        return Err(FsError::Corrupt("NTFS record size"));
    }
    if !(512..=65536).contains(&index) || !index.is_power_of_two() {
        return Err(FsError::Corrupt("NTFS index size"));
    }
    if mft_lcn == 0 || mft_lcn >= clusters {
        return Err(FsError::Corrupt("MFT outside the volume"));
    }
    Ok(Geometry {
        sector_bytes: sector as u32,
        cluster_bytes: cluster as u32,
        clusters,
        mft_lcn,
        record_bytes: record as u32,
        index_bytes: index as u32,
    })
}
