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
//! A block lend drained while its read is in flight (N1): a second thread
//! drops the attach of the reader, or the reader exits, while the drive still
//! holds the read. The drain takes the frames out, but the run must not go
//! back, or the next lend takes it first-fit and the late write lands in
//! the frames of another reader. Run with the hole list of the kernel and drain
//! rules, the two sides on two threads.

extern crate std;

use alloc::vec;
use alloc::vec::Vec;
use std::sync::{Arc, Barrier, Mutex};
use std::thread;

use super::holes::{give_back, take_hole, Holes};
use super::space::IOVA_BASE;
use crate::proofs::proofs_4::surface_import::table_rule::{
    drain_gives_run_back, for_attach, for_pid, take_where, Import,
};

const PAGE: u64 = 4096;
const DRIVER: u32 = 12;

struct Domain {
    next: u64,
    holes: Holes,
    records: Vec<Import>,
}

impl Domain {
    fn take(&mut self) -> u64 {
        take_hole(&mut self.holes, PAGE).unwrap_or_else(|| {
            self.next += PAGE;
            self.next - PAGE
        })
    }

    /// A drain, as drop.rs takes records out: the run goes back only when
    /// the rule says it may.
    fn drain(&mut self, which: impl Fn(&Import) -> bool) {
        for gone in take_where(&mut self.records, which) {
            if drain_gives_run_back(&gone) {
                give_back(&mut self.next, &mut self.holes, gone.iova, gone.length);
            }
        }
    }
}

fn lend(id: u64, lender: u32, handle: u64, iova: u64) -> Import {
    let runs = vec![(0x9_0000 + id * PAGE, PAGE)];
    let (pid, device_writes, device_id, epoch, length) = (DRIVER, true, 7, 1, PAGE);
    Import { id, pid, lender, device_writes, device_id, epoch, handle, iova, length, runs }
}

fn race(drop_side: fn(&mut Domain)) -> (u64, u64) {
    // A scanout above keeps the bump pointer up, so a run given back below
    // it becomes a hole the next map takes first.
    let mut d = Domain { next: IOVA_BASE, holes: Holes::new(), records: Vec::new() };
    let first = d.take();
    d.records.push(lend(1, 30, 0x21, first));
    let above = d.take();
    let mut scanout = lend(2, 40, 0x40, above);
    (scanout.pid, scanout.lender, scanout.device_writes) = (40, 40, false);
    d.records.push(scanout);
    let d = Arc::new(Mutex::new(d));
    let gate = Arc::new(Barrier::new(2));
    let (dd, g) = (d.clone(), gate.clone());
    // The other thread: the drain, then the lend of a second reader.
    let other = thread::spawn(move || {
        g.wait();
        let mut d = dd.lock().unwrap();
        drop_side(&mut d);
        let second = d.take();
        d.records.push(lend(3, 31, 0x22, second));
        second
    });
    // The read of the reader is in flight here: the drive has `first`.
    gate.wait();
    let second = other.join().unwrap();
    (first, second)
}

#[test]
fn a_second_thread_dropping_the_attach_leaves_the_in_flight_run_held() {
    let (first, second) = race(|d| d.drain(|i| for_attach(i, 30, 0x21)));
    assert_ne!(first, second, "the late write would land in the next lend");
}

#[test]
fn the_reader_exiting_mid_read_leaves_its_run_held() {
    let (first, second) = race(|d| d.drain(|i| for_pid(i, 30)));
    assert_ne!(first, second, "the late write would land in the next lend");
}

#[test]
fn a_drained_scanout_gives_its_run_back() {
    let mut d = Domain { next: IOVA_BASE, holes: Holes::new(), records: Vec::new() };
    let low = d.take();
    let mut s = lend(1, 40, 0x40, low);
    (s.pid, s.lender, s.device_writes) = (40, 40, false);
    d.records.push(s);
    let _top = d.take();
    d.drain(|i| for_pid(i, 40));
    assert_eq!(d.take(), low, "a display's run is reused");
}
