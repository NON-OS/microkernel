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

//! Read the primary and backup partition tables, disk plan and key header
//! from sectors preserved by an in-place update.

use nonos_disk_map::PLAN_LBA;

use super::classify::{classify, Installed, Keep};
use super::volume::plan_names_volume;
use super::why::NotKept;
use crate::boot_media::read::sectors;
use crate::crc32::crc32;
use crate::gpt::header::{build, Which};
use crate::gpt::{ARRAY_SECTORS, FIRST_USABLE_LBA};
use crate::sink::{BlockSink, SECTOR_SIZE};

/// Read whether an in-place update can keep the data volume. Refuse an
/// unreadable or divergent backup table before offering that update.
pub fn read_installed(disk: &mut dyn BlockSink) -> Keep {
    let Ok(total) = disk.capacity_sectors() else { return Keep::No(NotKept::Unread) };
    let Some(head) = sectors(disk, 0, FIRST_USABLE_LBA) else {
        return Keep::No(NotKept::Unread);
    };
    let Some(two) = sectors(disk, PLAN_LBA, 2) else { return Keep::No(NotKept::Unread) };
    let (plan, key) = two.split_at(SECTOR_SIZE);
    let keep = classify(total, &head, plan, key);
    let installed = match keep {
        Keep::Ready(installed) | Keep::NeedsPrepare(installed) => installed,
        Keep::No(_) => return keep,
    };
    let Some(primary) = head.get(2 * SECTOR_SIZE..) else { return Keep::No(NotKept::Table) };
    match check_backup(disk, &installed, primary) {
        Ok(()) => keep,
        Err(why) => Keep::No(why),
    }
}

fn check_backup(
    disk: &mut dyn BlockSink,
    installed: &Installed,
    primary: &[u8],
) -> Result<(), NotKept> {
    let layout = &installed.layout;
    let backup =
        sectors(disk, layout.backup_array_lba, ARRAY_SECTORS + 1).ok_or(NotKept::Unread)?;
    let (array, header) = backup.split_at(ARRAY_SECTORS as usize * SECTOR_SIZE);
    let expected = build(layout, installed.disk, crc32(primary), Which::Backup);
    if array == primary && header == expected {
        Ok(())
    } else {
        Err(NotKept::Table)
    }
}

/// Whether the plan of the disk names a data volume, as an installed disk
/// does and a live stick never does: the one sector the installer reads
/// of the disk its own boot runs from.
pub fn names_a_volume(disk: &mut dyn BlockSink) -> bool {
    sectors(disk, PLAN_LBA, 1).is_some_and(|s| plan_names_volume(&s))
}
