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

//! riscv64 interrupt mask: enable, disable and query `sstatus.SIE` on this
//! hart.

use core::arch::asm;

use super::csr::SSTATUS_SIE;

pub fn enable_interrupts() {
    // SAFETY: setting sstatus.SIE lets this hart take interrupts, whose trap
    // vector is installed before anything calls this; no `nomem`, so memory
    // accesses stay on their side of the change.
    unsafe {
        asm!("csrs sstatus, {}", in(reg) SSTATUS_SIE, options(nostack));
    }
}

pub fn disable_interrupts() {
    // SAFETY: clearing sstatus.SIE only stops this hart taking interrupts;
    // no `nomem`, so memory accesses stay on their side of the change.
    unsafe {
        asm!("csrc sstatus, {}", in(reg) SSTATUS_SIE, options(nostack));
    }
}

pub fn interrupts_enabled() -> bool {
    let sstatus: usize;
    // SAFETY: a CSRR of sstatus, readable in S-mode; the read changes no state.
    unsafe {
        asm!("csrr {}, sstatus", out(reg) sstatus, options(nostack));
    }
    (sstatus & SSTATUS_SIE) != 0
}
