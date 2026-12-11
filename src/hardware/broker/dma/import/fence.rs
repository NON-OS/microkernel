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

//! Lends parked until the next answer of their driver (`out_rule`).

extern crate alloc;

use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};
use spin::Mutex;

use super::out_rule::fenced;
use super::table_rule::Import;

// Taken after RECORDS is let go and before the capsules' table.
static PARKED: Mutex<Vec<(u64, Import)>> = Mutex::new(Vec::new());
static SEQ: AtomicU64 = AtomicU64::new(0);

/// `i`, taken out before its read was answered: its frames held out of the
/// allocator, its map left as it is until the next answer of the driver.
pub(super) fn park(i: &Import) {
    crate::sys::serial::println(b"[DMA] lend parked until its driver answers; frames held");
    for &(phys, len) in &i.runs {
        crate::memory::phys::quarantine::hold_lent(phys, len);
    }
    let mut parked = PARKED.lock();
    let at = SEQ.fetch_add(1, Ordering::AcqRel);
    parked.push((at, i.clone()));
}

/// Read before a request to a driver is sent; handed to `answered` with
/// the answer of the request.
pub(crate) fn mark() -> u64 {
    SEQ.load(Ordering::Acquire)
}

/// `driver` answered a request sent at `sent_at`: every lend of its parked
/// before then has had its read served, and leaves the domain. Unmapped
/// with the invalidation waited on, its frames go back (O-K11); a unit that
/// will not confirm the unmap keeps them for good instead.
pub(crate) fn answered(driver: u32, sent_at: u64) {
    let out = take(|at, i| i.pid == driver && fenced(at, sent_at));
    for i in &out {
        if crate::hardware::broker::confine::unmap(i.pid, i.iova, i.length, true) {
            crate::sys::serial::println(b"[DMA] parked lend fenced; frames returned");
        } else {
            super::drop::quarantine(&i.runs);
        }
        release(&i.runs);
    }
}

/// The driver lets the device go (`device` None: every one it holds): its
/// parked lends leave the domain unanswered, their runs held as `hold_back`
/// holds one; the frames are out of the allocator already.
pub(super) fn drain(driver: u32, device: Option<u64>) {
    let out = take(|_, i| i.pid == driver && device.is_none_or(|d| d == i.device_id));
    for i in &out {
        if !crate::hardware::broker::confine::unmap_held(i.pid, i.iova, i.length) {
            super::drop::quarantine(&i.runs);
        }
        // No answer fences the read now: the frames stay out for good.
        for &(phys, len) in &i.runs {
            crate::memory::phys::quarantine::hold(phys, len);
        }
        release(&i.runs);
    }
}

/// The hold of a parked lend ends; a kept hold on the same frames outlasts it.
fn release(runs: &[(u64, u64)]) {
    for &(phys, len) in runs {
        crate::memory::phys::quarantine::release_lent(phys, len);
    }
}

/// Bytes of the domain of the driver its parked lends still map.
pub(super) fn parked_bytes(driver: u32) -> u64 {
    let parked = PARKED.lock();
    let mut n = 0u64;
    for (_, i) in parked.iter() {
        if i.pid == driver {
            n = n.saturating_add(i.length);
        }
    }
    n
}

fn take(pick: impl Fn(u64, &Import) -> bool) -> Vec<Import> {
    let mut parked = PARKED.lock();
    let mut out = Vec::new();
    let mut k = 0;
    while k < parked.len() {
        if pick(parked[k].0, &parked[k].1) {
            out.push(parked.remove(k).1);
        } else {
            k += 1;
        }
    }
    out
}
