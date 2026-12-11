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

//! Turning a slot on and off for a grant, its waiter, and its counters,
//! written in syscall context.

use core::sync::atomic::Ordering;

use super::table::SLOTS;

pub(in crate::hardware::broker::irq) fn activate(slot_idx: usize, grant_id: u64, gsi: u32) {
    let slot = &SLOTS[slot_idx];
    slot.grant_id.store(grant_id, Ordering::Relaxed);
    slot.gsi.store(gsi, Ordering::Relaxed);
    slot.seq.store(0, Ordering::Relaxed);
    slot.overflow.store(0, Ordering::Relaxed);
    slot.active.store(true, Ordering::Release);
}

pub(in crate::hardware::broker::irq) fn deactivate(slot_idx: usize) {
    let slot = &SLOTS[slot_idx];
    slot.active.store(false, Ordering::Release);
    slot.grant_id.store(0, Ordering::Relaxed);
    slot.gsi.store(0, Ordering::Relaxed);
    slot.waiter.store(0, Ordering::Release);
}

pub(in crate::hardware::broker::irq) fn arm_waiter(slot_idx: usize, pid: u32) {
    SLOTS[slot_idx].waiter.store(pid, Ordering::Release);
}

pub(in crate::hardware::broker::irq) fn disarm_waiter(slot_idx: usize, pid: u32) {
    let _ = SLOTS[slot_idx].waiter.compare_exchange(pid, 0, Ordering::AcqRel, Ordering::Acquire);
}

pub(in crate::hardware::broker::irq) fn read_counters(slot_idx: usize) -> (u64, u64) {
    let slot = &SLOTS[slot_idx];
    (slot.seq.load(Ordering::Acquire), slot.overflow.load(Ordering::Acquire))
}
