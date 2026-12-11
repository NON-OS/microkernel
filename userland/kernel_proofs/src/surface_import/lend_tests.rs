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

use super::model::Domain;
use super::runs::{map_runs, runs, Mapped, Space, PAGE};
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

#[test]
fn the_drive_writes_only_inside_its_lend_and_reads_nothing_of_it() {
    let mut d = Domain { lend: true, ..Domain::default() };
    let surface = [0x9_0000, 0x9_1000, 0x9_2000, 0x9_3000];
    let iova = 0x40_0000;
    assert_eq!(map_runs(&mut d, iova, &runs(surface.into_iter())), Mapped::All);
    for p in 0..surface.len() as u64 {
        for at in [0, 8, PAGE - 8] {
            assert!(d.device_write(iova + p * PAGE + at), "page {p} + {at} not writable");
            assert!(!d.device_read(iova + p * PAGE + at), "page {p} readable through a lend");
        }
    }
    for outside in [iova - 8, iova - PAGE, iova + 4 * PAGE, iova + 4 * PAGE + 8, 0, u64::MAX & !7] {
        assert!(!d.device_write(outside), "a write at {outside:#x} outside the lend got through");
    }
    assert!(d.unmap(iova, 4 * PAGE), "the lend given back");
    assert!((0..4).all(|p| !d.device_write(iova + p * PAGE) && !d.reaches(iova + p * PAGE)));
    assert_eq!(d.invalidations, 1, "given back with the IOTLB invalidated");
}

#[test]
fn a_refused_lend_names_why() {
    use crate::block_lend::rule::{admit, admit_surface, LendRefusal};
    let all = [
        admit(false, true),
        admit(true, false),
        admit_surface(false, true, 1, 1),
        admit_surface(true, false, 1, 1),
        admit_surface(true, true, 1, 0),
        admit_surface(true, true, 1, 2),
    ];
    assert_eq!(
        all,
        [
            Err(LendRefusal::NoDevice),
            Err(LendRefusal::Unconfined),
            Err(LendRefusal::NotAttached),
            Err(LendRefusal::NotWritable),
            Err(LendRefusal::Size),
            Err(LendRefusal::Short),
        ]
    );
    assert_ne!(
        LendRefusal::Failed,
        LendRefusal::NoDevice,
        "a map the unit refused is its own answer"
    );
}
