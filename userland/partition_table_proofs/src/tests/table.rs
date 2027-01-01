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

//! Which table the reader believes: the primary when it and its array hold,
//! the backup when only it does, and none when the MBR, a CRC or the
//! partitions themselves say the table is damaged.

use super::build::{disk, put32, Part, SECTOR, SECTORS};
use crate::check::{self, reseal};
use crate::hardware::block_device::gpt::places::{NONOS_DATA, NONOS_PLAN, NONOS_STORE};
use crate::hardware::block_device::gpt::{Held, Table};

const PARTS: [Part; 3] = [(NONOS_STORE, 100, 199), (NONOS_PLAN, 200, 209), (NONOS_DATA, 300, 4000)];

fn held(t: Option<Table>) -> Option<Held> {
    match t {
        Some(Table::Named(_, h)) => Some(h),
        _ => None,
    }
}

#[test]
fn a_whole_table_is_read_from_the_primary() {
    assert_eq!(held(check::table(&disk(&PARTS, true))), Some(Held::Primary));
    assert_eq!(held(check::table(&disk(&PARTS, false))), Some(Held::Primary));
}

#[test]
fn a_damaged_primary_falls_to_the_backup() {
    let mut image = disk(&PARTS, true);
    image[512 + 16] ^= 1;
    assert_eq!(held(check::table(&image)), Some(Held::Backup));
}

#[test]
fn headers_that_disagree_keep_the_primary_and_say_so() {
    let mut image = disk(&PARTS, true);
    let last = SECTORS as usize - 1;
    image[last * 512 + 56] ^= 1;
    reseal(&mut image, last, SECTOR);
    assert_eq!(held(check::table(&image)), Some(Held::Disagreeing));
}

#[test]
fn a_damaged_array_with_no_backup_names_nothing() {
    let mut image = disk(&PARTS, false);
    image[2 * 512 + 32] ^= 1;
    assert_eq!(check::table(&image), Some(Table::Unbelieved));
}

#[test]
fn overlapping_partitions_name_nothing() {
    let image = disk(&[(NONOS_STORE, 100, 199), (NONOS_PLAN, 199, 209)], false);
    assert_eq!(check::table(&image), Some(Table::Unbelieved));
}

#[test]
fn a_partition_outside_the_usable_range_is_left_out() {
    let parts = [(NONOS_STORE, 100, 199), (NONOS_PLAN, 2, 20)];
    match check::table(&disk(&parts, false)) {
        Some(Table::Named(entries, _)) => assert_eq!(entries.len(), 1),
        other => panic!("{other:?}"),
    }
}

#[test]
fn without_a_protective_mbr_a_signature_is_not_believed() {
    let mut image = disk(&PARTS, false);
    image[510] = 0;
    assert_eq!(check::table(&image), Some(Table::Unbelieved));
    image[512..520].fill(0);
    assert_eq!(check::table(&image), Some(Table::NoGpt));
}

#[test]
fn an_mbr_that_protects_from_another_lba_protects_nothing() {
    let mut image = disk(&PARTS, false);
    put32(&mut image, 446 + 8, 2);
    assert_eq!(check::table(&image), Some(Table::Unbelieved));
}
