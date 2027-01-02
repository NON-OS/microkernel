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

//! A CPU running that the roster does not hold: one past MAX_CPUS, one the
//! tree never listed, or one started by mistake. Any index it took would be
//! those of another CPU, so it stops before it touches a per-CPU table.

use crate::arch::aarch64::timer::disable_timer;
use crate::sys::serial::Line;

/// Say which CPU, once, and wait for ever with interrupts masked. The line
/// goes through the lock of the console, which no per-CPU table backs.
pub fn park_outside_roster(affinity: u64) -> ! {
    super::stray::leave(affinity);
    Line::new()
        .str(b"[SMP] CPU with affinity ")
        .hex(affinity)
        .str(b" is not in the roster; parked")
        .end();
    park()
}

/// Wait for ever with interrupts masked and this CPU timer off, since a
/// timer that fires ends the wait even while masked.
pub(super) fn park() -> ! {
    disable_timer();
    loop {
        // SAFETY: masking and waiting only.
        unsafe { core::arch::asm!("msr daifset, #0xf", "wfi", options(nostack)) };
    }
}
