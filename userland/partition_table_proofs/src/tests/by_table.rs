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

//! A disk that holds another system from the factory is the NONOS disk only
//! where its own table names one store, one plan and one data partition. The
//! magic of the store sits at the fixed sector in every image here, which is
//! what keeps a disk NONOS was given whole.

use alloc::vec;
use alloc::vec::Vec;

use super::blocks;
use super::build::{disk, put64, Part, SECTORS};
use crate::check;
use crate::hardware::block_device::drive::Answer;
use crate::hardware::block_device::gpt::boot::{booted, Booted};
use crate::hardware::block_device::gpt::places::{NONOS_DATA, NONOS_PLAN, NONOS_STORE};
use crate::hardware::block_device::gpt::Extent;

pub(super) const OTHER: [u8; 16] = *b"another-system!!";
const FIXED_STORE: u64 = 256;
/// Clear of the fixed store, in blocks of 4096 bytes.
pub(super) const IN_BLOCKS: [Part; 3] =
    [(NONOS_STORE, 40, 59), (NONOS_PLAN, 60, 60), (NONOS_DATA, 61, 1000)];
const IN_SECTORS: [Part; 3] =
    [(NONOS_STORE, 300, 399), (NONOS_PLAN, 400, 401), (NONOS_DATA, 410, 4000)];

pub(super) fn with_magic(mut image: Vec<u8>) -> Vec<u8> {
    for sector in [FIXED_STORE, 300, 320] {
        image[sector as usize * 512..][..8].copy_from_slice(b"NONOSTR1");
    }
    image
}

/// Where a drive that is kept has its store, plan and data.
fn kept(image: &[u8], by_table: bool) -> Option<[Option<Extent>; 3]> {
    match check::drive(image, by_table, None) {
        Answer::Kept { places: p, .. } => Some([Some(p.store), Some(p.plan), p.data]),
        _ => None,
    }
}

const fn extent(first: u64, sectors: u64) -> Option<Extent> {
    Some(Extent { first, sectors })
}

/// No disk where the table alone counts, the fixed store on any other.
fn only_given_whole(image: &[u8]) {
    assert_eq!(check::drive(image, true, None), Answer::Unplaced);
    let fixed = kept(image, false).expect("a disk NONOS was given whole");
    assert_eq!(fixed[0].map(|s| s.first), Some(FIXED_STORE));
}

#[test]
fn no_gpt_is_no_disk() {
    only_given_whole(&with_magic(vec![0u8; SECTORS as usize * 512]));
}

#[test]
fn both_headers_failed_is_no_disk() {
    for (mut image, unit) in
        [(disk(&[(OTHER, 40, 60)], true), 512), (blocks::disk_of(8, &[(OTHER, 8, 20)]), 4096)]
    {
        let last = image.len() - unit;
        image[unit + 16] ^= 1;
        image[last + 16] ^= 1;
        only_given_whole(&with_magic(image));
    }
}

#[test]
fn no_nonos_partitions_is_no_disk() {
    only_given_whole(&with_magic(disk(&[(OTHER, 40, 60)], true)));
    only_given_whole(&with_magic(blocks::disk_of(8, &[(OTHER, 8, 20)])));
}

#[test]
fn anything_but_one_of_each_is_no_disk() {
    let [store, plan, data] = IN_BLOCKS;
    let again = |p: Part| (p.0, 1002, 1003);
    let sets: [&[Part]; 6] = [
        &[plan, data],
        &[store, data],
        &[store, plan],
        &[store, plan, data, again(data)],
        &[store, plan, data, again(store)],
        &[store, plan, data, again(plan)],
    ];
    for parts in sets {
        let image = with_magic(blocks::disk_of(8, parts));
        assert_eq!(check::drive(&image, true, None), Answer::Unplaced, "{}", parts.len());
    }
}

#[test]
fn one_of_each_is_kept_where_the_table_says() {
    let image = with_magic(blocks::disk_of(8, &IN_BLOCKS));
    let want = [extent(320, 160), extent(480, 8), extent(488, 7520)];
    assert_eq!(kept(&image, true), Some(want));
    let image = with_magic(disk(&IN_SECTORS, true));
    let want = [extent(300, 100), extent(400, 2), extent(410, 3591)];
    assert_eq!(kept(&image, true), Some(want));
}

#[test]
fn one_of_each_without_the_magic_is_no_disk() {
    let image = blocks::disk_of(8, &IN_BLOCKS);
    assert_eq!(check::drive(&image, true, None), Answer::Absent);
}

/// The record of a loader read from entry `number`, `sectors` blocks from
/// `start`: a GPT partition, named by the GUID `disk_of` gives that entry.
fn loader(number: u8, start: u64, sectors: u64) -> Booted {
    let mut record = [0u8; 40];
    record[0] = number;
    record[4..6].copy_from_slice(&[2, 2]);
    put64(&mut record, 8, start);
    put64(&mut record, 16, sectors);
    record[24..].fill(number);
    booted(&record).expect("the record of a GPT partition")
}

/// A table in sectors left on a disk whose own table counts in blocks: its
/// header fits the first block, its array a gap ahead of the partitions.
#[test]
fn a_table_in_sectors_beside_one_in_blocks_is_no_disk() {
    const ARRAY: usize = 48;
    let stale = disk(&IN_SECTORS, false);
    let mut image = blocks::disk_of(8, &[(OTHER, 40, 1000)]);
    image[512..1024].copy_from_slice(&stale[512..1024]);
    image[ARRAY * 512..][..32 * 512].copy_from_slice(&stale[1024..][..32 * 512]);
    put64(&mut image, 512 + 40, ARRAY as u64 + 32);
    put64(&mut image, 512 + 72, ARRAY as u64);
    check::reseal(&mut image, 1, 512);
    let image = with_magic(image);
    assert_eq!(check::drive(&image, true, None), Answer::Unplaced);
    assert!(matches!(check::drive(&image, false, None), Answer::Kept { named: true, .. }));
}

#[test]
fn the_partition_of_the_loader_is_known_by_a_table_in_blocks() {
    let image = with_magic(blocks::disk_of(8, &IN_BLOCKS));
    let loader = loader(3, 61, 940);
    for (at, want) in [(loader, true), (Booted { start: 62, ..loader }, false)] {
        let Answer::Kept { boot, .. } = check::drive(&image, true, Some(&at)) else {
            panic!("not kept")
        };
        assert_eq!(boot, want);
    }
}

#[test]
fn only_the_internal_ssd_of_apple_silicon_is_placed_by_its_table_alone() {
    const NVME: &str = include_str!("../../../../src/hardware/block_device/rows/nvme.rs");
    assert!(NVME.contains("\n    by_table: crate::arch::apple_silicon,\n"));
    for row in [
        include_str!("../../../../src/hardware/block_device/rows/ahci.rs"),
        include_str!("../../../../src/hardware/block_device/rows/usb_msc.rs"),
        include_str!("../../../../src/hardware/block_device/rows/virtio.rs"),
        include_str!("../../../../src/hardware/block_device/wire/row.rs"),
    ] {
        assert!(row.contains("\n    by_table: || false,\n"));
    }
}
