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

//! Physical runs a device may still reach. Kept runs, whose IOMMU unmap
//! failed, never return to the allocator. Lent runs, a block lend parked
//! until the next answer of its driver, return once that answer fences the read
//! and the lend is unmapped (`release_lent`). A free of a frame held either
//! way is swallowed and recorded; the release of a lent run makes the recorded
//! frees no other hold still meets. Empty on every machine whose units
//! answer and whose drivers finish their reads, so the free path pays one
//! atomic load.

use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;

#[path = "quarantine_lent.rs"]
mod lent;
#[path = "quarantine_rule.rs"]
mod rule;
#[path = "quarantine_scrub.rs"]
mod walk;

pub(crate) use lent::Swallowed;

static ANY: AtomicBool = AtomicBool::new(false);
static HELD: Mutex<lent::Held> = Mutex::new(lent::Held::new());

/// Keep `[start, start + len)` out of the allocator for good. Called outside
/// the lock of the allocator; the frames of the run may still be allocated to their
/// owner, whose free of them is then swallowed.
pub fn hold(start: u64, len: u64) {
    rule::add(&mut HELD.lock().kept, start, len);
    ANY.store(true, Ordering::Release);
}

/// Hold `[start, start + len)` for a parked lend, until `release_lent`.
pub fn hold_lent(start: u64, len: u64) {
    if len != 0 {
        HELD.lock().lent.push((start, len));
        ANY.store(true, Ordering::Release);
    }
}

/// The power-off wipe's share, once every device has stopped mastering the
/// bus: each run held, kept or lent, handed to `scrub`, with every frame
/// freed into it. A lock left held by a halted CPU is taken from it; false
/// when a CPU still running keeps it past what `again` allows.
pub fn scrub_held(scrub: impl FnMut(u64, u64), again: impl FnMut() -> bool) -> bool {
    crate::smp::free_after_stop(&HELD);
    walk::scrub_runs(ANY.load(Ordering::Acquire), || HELD.try_lock(), scrub, again)
}

/// Called by the allocator free, under its lock: true when the free is
/// swallowed because a device may still reach part of it.
pub(crate) fn swallow(f: Swallowed) -> bool {
    if !ANY.load(Ordering::Acquire) {
        return false;
    }
    let got = HELD.lock().swallow(f);
    if got == lent::Swallow::Kept {
        crate::sys::serial::println(b"[DMA] quarantine record full; a freed frame kept for good");
    }
    got != lent::Swallow::Free
}

/// The last byte of `[start, start + len)` a device may still reach, if
/// any: asked under the lock of the allocator, as `swallow` is, so a run is
/// never claimed over a hold, and the search goes on below it
/// (allocator/keeping_claim.rs).
pub(crate) fn held_top(start: u64, len: u64) -> Option<u64> {
    if !ANY.load(Ordering::Acquire) {
        return None;
    }
    HELD.lock().top_met(start, len)
}

/// The parked lend holding `[start, start + len)` is unmapped: its hold
/// ends, and every free it swallowed that no other hold meets is made now,
/// after the lock of the quarantine is let go and outside that of the allocator.
pub fn release_lent(start: u64, len: u64) {
    let due = HELD.lock().release(start, len);
    for f in due {
        let frame = super::Frame(f.start);
        let done = match (f.run, f.zero) {
            (true, false) => super::allocator::phys_free_contiguous(f.start, f.frames as usize),
            (true, true) => reported(f.start, f.frames as usize),
            (false, true) => super::allocator::phys_free_zeroed(frame),
            (false, false) => super::allocator::phys_deallocate_frame(frame),
        };
        if done.is_err() {
            crate::sys::serial::println(b"[DMA] a frame freed under a lend's hold did not go back");
        }
    }
}

/// A run the reported free kept: zeroed whole, then freed, now its hold ends.
fn reported(start: u64, frames: usize) -> super::PhysAllocResult<()> {
    match super::allocator::phys_free_contiguous_reported(start, frames) {
        super::allocator::FreeReport::Refused(e) => Err(e),
        _ => Ok(()),
    }
}
