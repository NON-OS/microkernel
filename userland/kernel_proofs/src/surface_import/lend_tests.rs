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
//! A block lend: a surface the reader holds attached, in the domain of the
//! the driver of drive for one call. Every path that ends either side takes it
//! out, it takes no scanout slot, and a scanout import is drained as before.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use super::table_rule::{for_attach, for_device, for_pid, held_by, take_where, Import};

const READER: u32 = 30;
const DRIVER: u32 = 12;
const DRIVE: u64 = 77;

fn record(id: u64, pid: u32, lender: u32, device_id: u64, handle: u64, writes: bool) -> Import {
    let iova = 0x40_0000 + id * 0x10_0000;
    let runs = vec![(0x9_0000, 0x1000)];
    Import {
        id,
        pid,
        lender,
        device_writes: writes,
        device_id,
        epoch: 1,
        handle,
        iova,
        length: 0x1000,
        runs,
    }
}

fn lend(id: u64, handle: u64) -> Import {
    record(id, DRIVER, READER, DRIVE, handle, true)
}

fn ids(list: &[Import]) -> Vec<u64> {
    list.iter().map(|i| i.id).collect()
}

#[test]
fn the_reader_letting_its_surface_go_takes_the_lend_out() {
    let mut list = vec![lend(1, 0x21), lend(2, 0x22)];
    assert_eq!(ids(&take_where(&mut list, |i| for_attach(i, READER, 0x21))), [1]);
    assert!(
        take_where(&mut list, |i| for_attach(i, DRIVER, 0x22)).is_empty(),
        "the driver attached nothing"
    );
    assert_eq!(ids(&list), [2]);
}

#[test]
fn the_drive_released_or_its_driver_gone_takes_the_lend_out() {
    let mut list =
        vec![lend(1, 0x21), lend(2, 0x22), record(3, DRIVER, DRIVER, DRIVE + 1, 0x23, false)];
    assert_eq!(ids(&take_where(&mut list, |i| for_device(i, DRIVER, DRIVE))), [1, 2]);
    assert_eq!(ids(&take_where(&mut list, |i| for_pid(i, DRIVER))), [3]);
    assert!(list.is_empty());
}

#[test]
fn the_reader_exiting_takes_out_every_lend_of_its_frames() {
    let mut list = vec![lend(1, 0x21), record(2, 40, 40, 5, 0x30, false), lend(3, 0x22)];
    assert_eq!(ids(&take_where(&mut list, |i| for_pid(i, READER))), [1, 3]);
    assert_eq!(ids(&list), [2], "another holder's scanout stays");
}

#[test]
fn a_lend_in_flight_takes_no_scanout_slot() {
    let list = vec![lend(1, 0x21), record(2, DRIVER, DRIVER, DRIVE, 0x24, false)];
    assert_eq!(held_by(&list, DRIVER), 1);
}
