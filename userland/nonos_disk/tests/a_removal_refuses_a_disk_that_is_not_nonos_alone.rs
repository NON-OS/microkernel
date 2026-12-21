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

//! A removal writes nothing to a disk unless its primary table is exactly
//! the installer's: not to a disk holding Windows, not to a blank disk, not
//! to a NØNOS table with a fifth partition beside the four, and not to a
//! NØNOS table whose header is damaged.

#[path = "common/gpt_sweep/crc.rs"]
mod crc;
#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/gpt_check.rs"]
mod gpt_check;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/table_edit.rs"]
mod table_edit;
#[path = "common/windows_disk.rs"]
mod windows_disk;

use mem_disk::MemDisk;
use nonos_disk::{install, remove, BlockSink, RemoveError, StoreImage, MIN_DISK_SECTORS};

const T: u64 = MIN_DISK_SECTORS;

fn installed() -> MemDisk {
    let f = files::files();
    let mut disk = MemDisk::new(T);
    install(&mut disk, &files::image(&f), StoreImage::empty(), entropy::ENTROPY, &mut |_| {})
        .unwrap();
    disk
}

fn refused(mut disk: MemDisk, what: &str) -> MemDisk {
    let before = disk.written.clone();
    assert_eq!(remove(&mut disk), Err(RemoveError::NotNonos), "{what}");
    assert!(disk.written == before, "{what}: written to");
    disk
}

#[test]
fn windows_and_blank_disks_are_refused() {
    let windows = refused(windows_disk::windows_disk(T), "a Windows disk");
    let primary = gpt_check::header(&windows, 1);
    assert_eq!(gpt_check::header(&windows, T - 1), primary, "Windows still has both tables");
    refused(MemDisk::new(T), "a blank disk");
}

#[test]
fn a_nonos_table_with_a_fifth_partition_is_refused() {
    let mut disk = installed();
    table_edit::edit(&mut disk, |_, array| {
        let basic = windows_disk::guid_bytes(windows_disk::BASIC);
        array[4 * 128..4 * 128 + 16].copy_from_slice(&basic);
        array[4 * 128 + 16..4 * 128 + 32].fill(0x77);
        table_edit::shift(array, 4 * 128 + 32, 40);
        table_edit::shift(array, 4 * 128 + 40, 200);
    });
    refused(disk, "a fifth partition");
}

#[test]
fn a_damaged_header_is_refused() {
    let mut disk = installed();
    let mut h = disk.read_sectors(1, 1);
    h[0] ^= 0xFF;
    disk.write_at(1, &h).unwrap();
    refused(disk, "a damaged header");
}
