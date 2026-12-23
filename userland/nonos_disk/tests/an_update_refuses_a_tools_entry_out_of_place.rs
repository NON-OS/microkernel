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

//! An update refuses a table whose tools entry is out of its place: before
//! the data partition, after the ESP, a second one where the ESP should
//! be, one whose name is not its own, or bytes in an entry past the ESP;
//! and one that reaches back over the data partition.

#[path = "common/gpt_sweep/crc.rs"]
mod crc;
#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_run.rs"]
mod install_run;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/table_edit.rs"]
mod table_edit;
#[path = "common/table_mirror.rs"]
mod table_mirror;
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_keep.rs"]
mod tools_keep;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use nonos_disk::Keep::{No, Ready};
use nonos_disk::{read_installed, BlockSink, NotKept, MIN_DISK_SECTORS, TOOLS_SECTORS};
use table_edit::{edit, shift};
use table_mirror::mirror;
use tools_keep::tools_disk;

/* One edit of the partition entries, in place. */
type Change<'a> = &'a dyn Fn(&mut [u8]);

#[test]
fn a_table_with_the_partition_out_of_its_place_is_refused() {
    let (mut disk, found) = tools_disk(MIN_DISK_SECTORS + TOOLS_SECTORS);
    let swap = |a: &mut [u8], i: usize, j: usize| {
        let entry = a[i * 128..i * 128 + 128].to_vec();
        a.copy_within(j * 128..j * 128 + 128, i * 128);
        a[j * 128..j * 128 + 128].copy_from_slice(&entry);
    };
    let tools_type: [u8; 16] = disk.read_sectors(2, 32)[384..400].try_into().unwrap();
    let changes: [Change; 5] = [
        &|a| swap(a, 2, 3),
        &|a| swap(a, 3, 4),
        &|a| a[4 * 128..4 * 128 + 16].copy_from_slice(&tools_type),
        &|a| a[3 * 128 + 56] ^= 1,
        &|a| a[5 * 128 + 56] = b'X',
    ];
    for (i, change) in changes.iter().enumerate() {
        let backup = disk.sectors - 33;
        let before = (disk.read_sectors(1, 33), disk.read_sectors(backup, 33));
        edit(&mut disk, |_, a| change(a));
        mirror(&mut disk);
        assert_eq!(read_installed(&mut disk), No(NotKept::Table), "change {i}");
        disk.write_at(1, &before.0).unwrap();
        disk.write_at(backup, &before.1).unwrap();
    }
    edit(&mut disk, |_, a| shift(a, 3 * 128 + 32, -2048));
    mirror(&mut disk);
    assert_eq!(read_installed(&mut disk), No(NotKept::Moved), "over the data partition");
    edit(&mut disk, |_, a| shift(a, 3 * 128 + 32, 2048));
    mirror(&mut disk);
    assert_eq!(read_installed(&mut disk), Ready(found));
}
