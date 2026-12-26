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

//! CPACR_EL1.FPEN: turning FP and SIMD access on, or off so that the next use
//! traps for the lazy FPU path.

use core::arch::asm;

const CPACR_FPEN_FULL: u64 = 0b11 << 20;
const CPACR_FPEN_TRAP: u64 = 0b00 << 20;
const CPACR_FPEN_MASK: u64 = 0b11 << 20;

pub fn enable() {
    let mut cpacr: u64;
    // SAFETY: EL1 reads its own CPACR_EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, cpacr_el1", out(reg) cpacr, options(nomem, nostack));
    }
    cpacr = (cpacr & !CPACR_FPEN_MASK) | CPACR_FPEN_FULL;
    // No `nomem`: callers use the vector registers straight after, and a load
    // into one must not be moved above the write that stops it trapping.
    // SAFETY: EL1 writes its own CPACR_EL1, changing only FPEN: FP and SIMD
    // stop trapping, which no state depends on. The ISB orders it.
    unsafe {
        asm!("msr cpacr_el1, {}", "isb", in(reg) cpacr, options(nostack));
    }
}

/// Whether FP and SIMD run at EL1 and EL0 on this CPU.
fn is_open() -> bool {
    let cpacr: u64;
    // SAFETY: EL1 reads its own CPACR_EL1; the read changes no state.
    unsafe { asm!("mrs {}, cpacr_el1", out(reg) cpacr, options(nomem, nostack)) };
    cpacr & CPACR_FPEN_MASK == CPACR_FPEN_FULL
}

pub fn disable() {
    let mut cpacr: u64;
    // SAFETY: EL1 reads its own CPACR_EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, cpacr_el1", out(reg) cpacr, options(nomem, nostack));
    }
    cpacr = (cpacr & !CPACR_FPEN_MASK) | CPACR_FPEN_TRAP;
    // SAFETY: EL1 writes its own CPACR_EL1, changing only FPEN: later FP or
    // SIMD use traps, which the trap handler takes as a lazy-FPU fault.
    unsafe {
        asm!("msr cpacr_el1, {}", "isb", in(reg) cpacr, options(nomem, nostack));
    }
}

/// Run `f` with FP and SIMD open, then leave them as they were. A read of
/// ZCR_EL1 and RDSVL trap to EL1 itself while CPACR_EL1.FPEN is shut.
pub(in crate::arch::aarch64) fn while_open<T>(f: impl FnOnce() -> T) -> T {
    let was_open = is_open();
    enable();
    let out = f();
    if !was_open {
        disable();
    }
    out
}
