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

//! What `MkThreadRedirect` holds: the handler of each process, and each marked
//! the slot of thread (slots.rs) with the context a delivery took from it. The
//! context lives here, in the kernel, never on the user stack, so nothing
//! the handler writes reaches it. Every slot is made at mark time; the tick
//! path allocates nothing.

use alloc::collections::BTreeMap;
use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;

use super::slots::Slots;
use crate::arch::context::SavedUser;
use crate::arch::guest::HeldFpu;

static HANDLERS: Mutex<BTreeMap<u32, u64>> = Mutex::new(BTreeMap::new());
// Lock order: SLOTS, then a process-table read, then a thread FP slot
// (aarch64 keep_into and give_back); never SLOTS under a table guard.
static SLOTS: Mutex<Slots<SavedUser, HeldFpu>> = Mutex::new(Slots::new());
/// Whether any thread is marked, read by every user tick without a lock.
static ANY: AtomicBool = AtomicBool::new(false);

pub(super) fn set_handler(group: u32, handler: u64) {
    let mut h = HANDLERS.lock();
    if handler == 0 {
        h.remove(&group);
    } else {
        h.insert(group, handler);
    }
}

pub(super) fn handler_of(group: u32) -> u64 {
    HANDLERS.lock().get(&group).copied().unwrap_or(0)
}

/// System-call side: mark `tid`, making its slot and FPU area if it has
/// none. False, with nothing marked, when there is no memory for the slot.
pub(super) fn mark(tid: u32) -> bool {
    // The area is made before the lock, so a tick on another CPU never waits
    // on the allocator; one made for a slot that appeared meanwhile is freed
    // after the lock.
    let mut fresh = if SLOTS.lock().has(tid) { None } else { crate::arch::guest::fpu_blank() };
    let mut slots = SLOTS.lock();
    let marked = slots.mark(tid, || fresh.take()).is_some();
    ANY.store(slots.any(), Ordering::Release);
    drop(slots);
    drop(fresh);
    marked
}

pub(super) fn any() -> bool {
    ANY.load(Ordering::Acquire)
}

pub(super) fn pending(tid: u32) -> bool {
    SLOTS.lock().pending(tid)
}

/// Tick side: `f` with the slots, ANY kept current after it.
pub(super) fn with_slots<R>(f: impl FnOnce(&mut Slots<SavedUser, HeldFpu>) -> R) -> R {
    let mut slots = SLOTS.lock();
    let r = f(&mut slots);
    ANY.store(slots.any(), Ordering::Release);
    r
}

/// Marks taken at delivery and not delivered, since boot.
pub fn dropped() -> u64 {
    SLOTS.lock().dropped()
}

pub fn forget_thread(tid: u32) {
    let gone = with_slots(|s| s.forget(tid));
    // The FPU area of the slot is freed here, outside the lock.
    drop(gone);
}

pub fn forget_process(group: u32) {
    HANDLERS.lock().remove(&group);
}
