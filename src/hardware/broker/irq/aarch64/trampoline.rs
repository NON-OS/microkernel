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

//! aarch64 IRQ trampoline `handle`: masks a line until `MkIrqAck`,
//! bumps the pending count of the grant, and try-wakes the waiting process.

use core::sync::atomic::Ordering;

use crate::arch::aarch64::interrupt_controller::lines;
use crate::process::scheduler::dispatch::try_wake::try_wake_process;

use super::pending_find;

// Called from the dispatch path of the controller with the live line. Bumps the
// per-grant pending counter and wakes the waiter of the grant.
pub(super) fn handle(intid: u32) {
    let Some(e) = pending_find::find_by_intid(intid) else { return };
    // A line stays asserted until the device is serviced, so it is masked
    // until `MkIrqAck`; a message is an edge, and masking an LPI is a
    // command to the ITS, which no interrupt handler waits on. Masked before it
    // is counted: a driver that polls acknowledges as soon as the count moves,
    // and a mask landing after that would never be undone.
    if !e.message.load(Ordering::Acquire) {
        lines::mask(intid);
    }
    let prev = e.pending.fetch_add(1, Ordering::AcqRel);
    if prev == u64::MAX {
        e.overflow.fetch_add(1, Ordering::Relaxed);
    }
    // Try only: the code this interrupt cut into may hold the waiter
    // scheduler state. A wake that cannot land now goes back for the
    // next delivery; the timeout of the waiter bounds the delay.
    let waiter = e.waiter.swap(0, Ordering::AcqRel);
    if waiter != 0 && !try_wake_process(waiter) {
        let _ = e.waiter.compare_exchange(0, waiter, Ordering::AcqRel, Ordering::Relaxed);
    }
}
