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

//! The kernel side of a lend killed mid-read, as drop.rs and fence.rs
//! run it, over the IOMMU model: kill_tests.

extern crate alloc;

use alloc::vec::Vec;

use super::model::Domain;
use super::out_rule::fenced;
use super::quarantine_rule::{add, meets};
use super::runs::{map_runs, Mapped, PAGE};
use super::table_rule::{drain_gives_run_back, for_pid, take_where, Import};

pub const READER: u32 = 30;
pub const DRIVER: u32 = 12;
pub const IOVA: u64 = 0x40_0000;
pub const FRAMES: [u64; 3] = [0x9_0000, 0x9_1000, 0x7_0000];

/// The side of the kernel: the live records, the parked lends with the counter
/// they were parked at, the quarantine, the counter.
#[derive(Default)]
pub struct Kernel {
    pub records: Vec<Import>,
    pub parked: Vec<(u64, Import)>,
    pub kept: Vec<(u64, u64)>,
    pub seq: u64,
}

impl Kernel {
    /// drop.rs `take_out`, then fence.rs `park` for a lend.
    pub fn exit(&mut self, d: &mut Domain, pid: u32) {
        for i in take_where(&mut self.records, |i| for_pid(i, pid)) {
            if drain_gives_run_back(&i) {
                assert!(super::runs::Space::unmap(d, i.iova, i.length));
            } else {
                for &(p, l) in &i.runs {
                    add(&mut self.kept, p, l);
                }
                self.parked.push((self.seq, i));
                self.seq += 1;
            }
        }
    }

    /// fence.rs `answered`.
    pub fn answered(&mut self, d: &mut Domain, driver: u32, sent_at: u64) {
        let out = take_parked(&mut self.parked, driver, sent_at);
        for i in out {
            assert!(super::runs::Space::unmap(d, i.iova, i.length));
        }
    }

    /// The allocator free of the frames of the reader as its surface goes: a
    /// kept frame free is a no-op, so it is never handed out again.
    pub fn freed(&self, frame: u64) -> bool {
        !meets(&self.kept, frame, PAGE)
    }
}

fn take_parked(parked: &mut Vec<(u64, Import)>, driver: u32, sent_at: u64) -> Vec<Import> {
    let mut out = Vec::new();
    let mut k = 0;
    while k < parked.len() {
        if parked[k].1.pid == driver && fenced(parked[k].0, sent_at) {
            out.push(parked.remove(k).1);
        } else {
            k += 1;
        }
    }
    out
}

pub fn lent(d: &mut Domain) -> Import {
    let runs: Vec<(u64, u64)> = super::runs::runs(FRAMES.into_iter());
    assert_eq!(map_runs(d, IOVA, &runs), Mapped::All);
    let length = FRAMES.len() as u64 * PAGE;
    let (pid, lender, device_writes, device_id, epoch, handle) = (DRIVER, READER, true, 7, 1, 0x21);
    Import { id: 1, pid, lender, device_writes, device_id, epoch, handle, iova: IOVA, length, runs }
}
