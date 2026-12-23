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

//! An update keeps a tools partition where the table puts it, between the
//! data and boot partitions, and writes nothing into it. One from a smaller
//! ceiling still updates; one past the ceiling, off the data partition or
//! the boot partition, or of part MiBs is refused.

#[path = "common/gpt_sweep/crc.rs"]
mod crc;
#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/newer.rs"]
mod newer;
#[path = "common/table_edit.rs"]
mod table_edit;
#[path = "common/table_mirror.rs"]
mod table_mirror;
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_keep.rs"]
mod tools_keep;

use mem_disk::MemDisk;
use nonos_disk::Keep::{No, Ready};
use nonos_disk::{read_installed, update, BlockSink, NotKept, StoreImage};
use nonos_disk::{MIN_DISK_SECTORS, TOOLS_SECTORS};
use table_edit::{edit, shift};
use table_mirror::mirror;
use tools_keep::tools_disk;

const MIB: i64 = 2048;
/* Entry 2 is the data partition, 3 the tools partition, 4 the ESP. */
const DATA_LAST: usize = 2 * 128 + 40;
const TOOLS_FIRST: usize = 3 * 128 + 32;
const TOOLS_LAST: usize = 3 * 128 + 40;

#[test]
fn an_update_keeps_the_partition_and_writes_nothing_into_it() {
    let (mut disk, found) = tools_disk(MIN_DISK_SECTORS + TOOLS_SECTORS);
    let tools = found.layout.tools.expect("a tools partition");
    disk.write_at(tools.first, &[0x7B; 8 * 512]).unwrap();
    disk.write_at(tools.end() - 1, &[0x7C; 512]).unwrap();
    assert_eq!(read_installed(&mut disk), Ready(found));
    let f = newer::newer();
    let image = files::image(&f);
    let r = update(&mut disk, &found, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {});
    let r = r.expect("the update");
    assert_eq!((r.layout, r.partitions), (found.layout, found.partitions));
    assert!(disk.read_sectors(tools.first, 8).iter().all(|&b| b == 0x7B));
    assert!(disk.read_sectors(tools.end() - 1, 1).iter().all(|&b| b == 0x7C));
    assert_eq!(read_installed(&mut disk), Ready(found));
}

#[test]
fn a_partition_off_the_layout_is_refused_and_a_smaller_one_kept() {
    let (mut disk, found) = tools_disk(MIN_DISK_SECTORS + TOOLS_SECTORS + (1 << 22));
    let refused = |disk: &mut MemDisk, why: NotKept, change: &dyn Fn(&mut [u8], i64)| {
        edit(disk, |_, a| change(a, 1));
        assert_eq!(read_installed(disk), No(why));
        edit(disk, |_, a| change(a, -1));
    };
    let moves = [(TOOLS_FIRST, -1), (TOOLS_FIRST, 1), (TOOLS_LAST, -1), (TOOLS_LAST, 1)];
    for (at, by) in moves.into_iter().chain([(TOOLS_LAST, -MIB)]) {
        refused(&mut disk, NotKept::Moved, &|a, k| shift(a, at, k * by));
    }
    let boundary = |by: i64| {
        move |a: &mut [u8], k: i64| {
            shift(a, DATA_LAST, k * by);
            shift(a, TOOLS_FIRST, k * by);
        }
    };
    refused(&mut disk, NotKept::Moved, &boundary(-MIB));
    refused(&mut disk, NotKept::Moved, &boundary(-1));
    refused(&mut disk, NotKept::Moved, &boundary(1));
    edit(&mut disk, |_, a| boundary(MIB)(a, 1));
    mirror(&mut disk);
    let Ready(smaller) = read_installed(&mut disk) else { panic!("a smaller one updates") };
    assert_eq!(smaller.layout.tools.map(|t| t.sectors), Some(TOOLS_SECTORS - MIB as u64));
    edit(&mut disk, |_, a| boundary(MIB)(a, -1));
    mirror(&mut disk);
    assert_eq!(read_installed(&mut disk), Ready(found));
}

#[test]
fn a_table_with_the_partition_out_of_its_place_is_refused() {
    let (mut disk, found) = tools_disk(MIN_DISK_SECTORS + TOOLS_SECTORS);
    let swap = |a: &mut [u8], i: usize, j: usize| {
        let entry = a[i * 128..i * 128 + 128].to_vec();
        a.copy_within(j * 128..j * 128 + 128, i * 128);
        a[j * 128..j * 128 + 128].copy_from_slice(&entry);
    };
    let tools_type: [u8; 16] = disk.read_sectors(2, 32)[384..400].try_into().unwrap();
    let changes: [&dyn Fn(&mut [u8]); 4] = [
        &|a| swap(a, 2, 3),
        &|a| swap(a, 3, 4),
        &|a| a[4 * 128..4 * 128 + 16].copy_from_slice(&tools_type),
        &|a| a[3 * 128 + 56] ^= 1,
    ];
    for (i, change) in changes.iter().enumerate() {
        let before = disk.read_sectors(1, 33);
        edit(&mut disk, |_, a| change(a));
        assert_eq!(read_installed(&mut disk), No(NotKept::Table), "change {i}");
        disk.write_at(1, &before).unwrap();
    }
    assert_eq!(read_installed(&mut disk), Ready(found));
}
