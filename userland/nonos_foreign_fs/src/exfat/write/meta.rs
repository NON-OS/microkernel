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

//! What the writer needs beyond what a reader does: where the allocation
//! bitmap lies, how many copies of the table to keep equal, and the up-case
//! table, which every new name is hashed through and which must read and
//! match its checksum. All three are found once, from the boot sector and
//! the root directory.

use super::super::special::scan;
use super::super::upcase::{load, Upcase};
use super::super::volume::ExFat;
use crate::le::u32_at;
use crate::{FsError, Sectors};

pub(super) struct Meta {
    pub bitmap_at: u64,
    pub fats: u32,
    pub fat_bytes: u64,
    pub upcase: Upcase,
}

pub(super) fn meta<S: Sectors>(v: &mut ExFat<S>) -> Result<Meta, FsError> {
    let mut bs = [0u8; 512];
    v.bytes(0, &mut bs)?;
    let fat_bytes = u32_at(&bs, 84) as u64 * v.geo.sector_bytes as u64;
    let (bc, blen) = scan(v)?.bitmap.ok_or(FsError::Corrupt("no allocation bitmap"))?;
    if blen < (v.geo.clusters as u64).div_ceil(8) || bc < 2 || bc > v.geo.clusters + 1 {
        return Err(FsError::Corrupt("allocation bitmap"));
    }
    Ok(Meta { bitmap_at: v.cluster_offset(bc), fats: bs[110] as u32, fat_bytes, upcase: load(v)? })
}
