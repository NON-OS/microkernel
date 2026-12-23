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

//! The print an install checks a disk by before its first write: one byte
//! changed in any sector it covers changes it, one changed elsewhere does
//! not, and a disk of any size, too small for an install among them, has
//! one.

#[path = "common/mem_disk.rs"]
mod mem_disk;

use mem_disk::MemDisk;
use nonos_disk::{fingerprint, BlockSink, MIN_DISK_SECTORS};
use nonos_disk_map::PLAN_LBA;

const TOTAL: u64 = MIN_DISK_SECTORS;
/// The sectors of one GPT array.
const ARRAY: u64 = 32;

fn with_byte(lba: u64) -> [u8; 32] {
    let mut disk = MemDisk::new(TOTAL);
    disk.write_at(lba, &[0x5A; 512]).expect("a write");
    fingerprint(&mut disk, TOTAL).expect("a print")
}

#[test]
fn every_sector_it_covers_changes_it() {
    let blank = fingerprint(&mut MemDisk::new(TOTAL), TOTAL).expect("a print");
    let head = 2 + ARRAY + 128;
    let tail = TOTAL - ARRAY - 1;
    for lba in [0, 1, 2 + ARRAY, head - 1, PLAN_LBA, PLAN_LBA + 1, tail, TOTAL - 1] {
        assert_ne!(with_byte(lba), blank, "sector {lba}");
    }
    for lba in [head, PLAN_LBA - 1, PLAN_LBA + 2, tail - 1] {
        assert_eq!(with_byte(lba), blank, "sector {lba} is not in the print");
    }
}

#[test]
fn a_disk_of_any_size_has_one() {
    let head = 2 + ARRAY + 128;
    for total in [0, 1, 2, 34, head, head + ARRAY, head + ARRAY + 1, PLAN_LBA + 2 + ARRAY] {
        let mut disk = MemDisk::new(total);
        let print = fingerprint(&mut disk, total).expect("a print");
        if total > 0 {
            disk.write_at(0, &[1; 512]).expect("a write");
            assert_ne!(fingerprint(&mut disk, total), Ok(print), "{total} sectors");
        }
    }
}
