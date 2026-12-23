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

//! What a removal clears, read off the disk's own table, in the order it
//! clears it.
//!
//! The boot sectors of the ESP go first, so no firmware starts a NØNOS half
//! removed. Then the store header, the disk plan with the key header, and
//! the header ring of the data volume, so nothing opens the store or the
//! volume, and the list of a tools partition, so nothing serves a toolchain
//! from it. The backup table follows and the primary table is last: until
//! that write the table still names the disk as NØNOS, so a removal that
//! stopped anywhere is refused by nothing and can be run again.

use alloc::vec::Vec;

use nonos_disk_map::{HEADER_RING_SECTORS, PLAN_LBA};
use nonos_toolchain_bundle::LIST_LEN;

use super::error::RemoveError;
use crate::boot_media::read::sectors;
use crate::gpt::{ARRAY_SECTORS, FIRST_USABLE_LBA};
use crate::keep::{placed, read_table};
use crate::layout::Extent;
use crate::sink::{BlockSink, SECTOR_SIZE};

/// The FAT32 reserved sectors at the head of the ESP: the boot sector, its
/// FSInfo and the backup boot sector at 6 all lie in them.
const ESP_HEAD_SECTORS: u64 = 32;

/// The list at the head of the tools partition (adr/0024).
const LIST_SECTORS: u64 = (LIST_LEN / SECTOR_SIZE) as u64;

/// The runs a removal zeroes, as (first sector, sector count).
pub struct Removal {
    pub total_sectors: u64,
    pub runs: Vec<(u64, u64)>,
}

impl Removal {
    pub fn sectors(&self) -> u64 {
        self.runs.iter().map(|&(_, n)| n).sum()
    }
}

/// The removal of `disk`, or why it is refused. Reads only.
pub fn removal(disk: &mut dyn BlockSink) -> Result<Removal, RemoveError> {
    let total = disk.capacity_sectors().map_err(|_| RemoveError::Unread)?;
    let head = sectors(disk, 0, FIRST_USABLE_LBA).ok_or(RemoveError::Unread)?;
    let table = read_table(total, &head).map_err(|_| RemoveError::NotNonos)?;
    let [Some(store), _, Some(data), tools, Some(esp)] = table.extents else {
        return Err(RemoveError::NotNonos);
    };
    /* A tools entry is written to only where an update would keep it. */
    if tools.is_some() && placed(total, &table.extents).is_err() {
        return Err(RemoveError::NotNonos);
    }
    let head_of = |x: Extent, n: u64| (x.first, x.sectors.min(n));
    let backup = total - 1 - ARRAY_SECTORS;
    let mut runs = alloc::vec![
        head_of(esp, ESP_HEAD_SECTORS),
        (store.first, 1),
        (PLAN_LBA, 2),
        head_of(data, HEADER_RING_SECTORS),
    ];
    runs.extend(tools.map(|t| head_of(t, LIST_SECTORS)));
    runs.extend([(backup, ARRAY_SECTORS + 1), (0, FIRST_USABLE_LBA)]);
    Ok(Removal { total_sectors: total, runs })
}
