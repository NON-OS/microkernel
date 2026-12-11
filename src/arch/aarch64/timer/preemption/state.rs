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

//! The physical timer INTID from the device tree, and the test for whether
//! an interrupt is the preemption tick.

use core::sync::atomic::{AtomicU32, Ordering};

static PHYS_INTID: AtomicU32 = AtomicU32::new(0);

pub fn configure(intid: u32) {
    PHYS_INTID.store(intid, Ordering::Release);
}

/// Whether `intid` is that of the preemption timer, the tick the kernel per-tick
/// work hangs off.
pub fn is_preemption_tick(intid: u32) -> bool {
    intid != 0 && intid == phys_intid()
}

/// The line the preemption tick is claimed under, once the device tree
/// timer node gave one. An interrupt controller with no INTID of its own for
/// the timer serves this line when the timer fires.
pub fn tick_line() -> Option<u32> {
    match phys_intid() {
        0 => None,
        line => Some(line),
    }
}

pub(super) fn phys_intid() -> u32 {
    PHYS_INTID.load(Ordering::Acquire)
}
