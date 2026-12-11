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

//! ICC_IAR0/1_EL1, ICC_EOIR0/1_EL1 and ICC_DIR_EL1: acknowledging, ending
//! and deactivating Group 0 and Group 1 interrupts on this CPU.

use core::arch::asm;

pub fn acknowledge_interrupt() -> Option<u32> {
    let iar: u64;
    // SAFETY: reading ICC_IAR1_EL1 acknowledges the highest-priority pending
    // Group 1 interrupt, which is what the IRQ vector is entered for; it
    // touches no memory.
    unsafe {
        asm!("mrs {0}, icc_iar1_el1", out(reg) iar, options(nostack));
    }
    super::super::intid::acknowledged((iar & 0xFF_FFFF) as u32)
}

/// The Group 0 interrupt the FIQ of this CPU is for, if any.
pub fn acknowledge_group0() -> Option<u32> {
    let iar: u64;
    // SAFETY: reading ICC_IAR0_EL1 acknowledges the highest-priority pending
    // Group 0 interrupt, which is what the FIQ vector is entered for.
    unsafe {
        asm!("mrs {0}, icc_iar0_el1", out(reg) iar, options(nostack));
    }
    super::super::intid::acknowledged((iar & 0xFF_FFFF) as u32)
}

/// End a Group 0 interrupt `acknowledge_group0` returned.
pub fn end_group0(intid: u32) {
    // SAFETY: a write of the INTID this CPU acknowledged.
    unsafe {
        asm!("msr icc_eoir0_el1, {0}", "isb", in(reg) intid as u64, options(nostack));
    }
}

pub fn end_interrupt(intid: u32) {
    // SAFETY: an EOI write to the CPU interface only drops the running
    // priority for `intid`; it touches no memory. The ISB orders it.
    unsafe {
        asm!("msr icc_eoir1_el1, {0}", "isb", in(reg) intid as u64, options(nostack));
    }
}

pub fn drop_priority(intid: u32) {
    // SAFETY: a deactivate write to the CPU interface only ends `intid`
    // active state; it touches no memory.
    unsafe {
        asm!("msr icc_dir_el1, {0}", in(reg) intid as u64, options(nostack));
    }
}
