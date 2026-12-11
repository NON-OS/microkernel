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

//! Masking and unmasking all of D, A, I and F in DAIF, and reading whether
//! any of them is masked.

use core::arch::asm;

pub fn enable_interrupts() {
    // SAFETY: unmasking DAIF lets this CPU take exceptions, whose vectors
    // are installed before the kernel runs anything that calls this. No
    // `nomem`: memory accesses must not move across the unmask.
    unsafe {
        asm!("msr daifclr, #0xf", options(nostack));
    }
}

pub fn disable_interrupts() {
    // SAFETY: masking DAIF only stops this CPU taking exceptions. No
    // `nomem`: memory accesses must not move across the mask.
    unsafe {
        asm!("msr daifset, #0xf", options(nostack));
    }
}

pub fn interrupts_enabled() -> bool {
    let daif: u64;
    // SAFETY: an MRS of DAIF, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, daif", out(reg) daif, options(nostack));
    }
    (daif & 0x3C0) == 0
}
