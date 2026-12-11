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

//! Imports taken out by what ends them: the attach that held the frames, the
//! device release or revoke, the exit of the holder. Each leaves the device
//! domain before the caller goes on to let the frames go, or, a lend whose
//! read no answer has ended, is parked with its frames kept (`fence`).

extern crate alloc;

use alloc::vec::Vec;

use super::records::RECORDS;
use super::table_rule::Import;
use super::table_rule::{drain_gives_run_back, for_attach, for_device, for_pid, take_where};

/// `pid` lets its attach of `handle` go: under the gate of the registry.
pub fn drop_for_attach(pid: u32, handle: u64) {
    let gone = take_where(&mut RECORDS.lock(), |i| for_attach(i, pid, handle));
    take_all(gone);
}

/// The surface `handle` is gone, every holder with it.
pub fn drop_for_handle(handle: u64) {
    let gone = take_where(&mut RECORDS.lock(), |i| i.handle == handle);
    take_all(gone);
}

/// `device_id`, held by `pid`, is released or revoked.
pub(in crate::hardware::broker) fn drop_for_device(pid: u32, device_id: u64) {
    let gone = take_where(&mut RECORDS.lock(), |i| for_device(i, pid, device_id));
    take_all(gone);
    super::fence::drain(pid, Some(device_id));
}

/// The holder `pid` exits, as a device holder or a lender.
pub fn drop_for_pid(pid: u32) {
    let gone = take_where(&mut RECORDS.lock(), |i| for_pid(i, pid));
    take_all(gone);
    super::fence::drain(pid, None);
}

fn take_all(gone: Vec<Import>) {
    for i in &gone {
        take_out(i);
    }
}

/// Out of the domain of the device, as `out_rule` says: a lend taken out here
/// has a read no answer has ended, so it is parked until its driver next
/// answer; the map of a scanout import goes now, the invalidation waited on, and
/// its frames are quarantined only if the unit will not confirm that.
pub(super) fn take_out(i: &Import) {
    if !drain_gives_run_back(i) {
        super::fence::park(i);
        return;
    }
    if !crate::hardware::broker::confine::unmap(i.pid, i.iova, i.length, true) {
        quarantine(&i.runs);
    }
}

/// A lend whose read the driver answered: the read is over, so its run and
/// its frames go back as the do of a scanout.
pub(super) fn take_out_answered(i: &Import) {
    if !crate::hardware::broker::confine::unmap(i.pid, i.iova, i.length, true) {
        quarantine(&i.runs);
    }
}

pub(super) fn quarantine(runs: &[(u64, u64)]) {
    crate::sys::serial::println(b"[DMA] imported surface still reachable; frames quarantined");
    for &(phys, len) in runs {
        crate::memory::phys::quarantine::hold(phys, len);
    }
}
