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

//! `stop_timer`: masks the local APIC timer LVT and zeroes its initial count
//! so no further tick arrives on this CPU.

use super::constants::{LAPIC_LVT_TIMER, LAPIC_TIMER_INIT, LVT_MASKED};
use super::regs::lapic_write_raw;

// Mask the timer LVT and zero the initial count so the next outgoing
// tick will not arrive. Safe to call on an already-stopped timer.
pub fn stop_timer() {
    // SAFETY: the timer LVT and initial count are writable in both modes;
    // masking the LVT and zeroing the count only stops the timer of this cpu.
    unsafe {
        lapic_write_raw(LAPIC_LVT_TIMER, LVT_MASKED);
        lapic_write_raw(LAPIC_TIMER_INIT, 0);
    }
}
