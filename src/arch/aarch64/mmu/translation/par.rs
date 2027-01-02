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

//! PAR_EL1, where AT leaves its answer. An exception handler that asks the
//! walker puts back what it found here: the code it interrupted may stand
//! between its own AT and the read of the answer.

use core::arch::asm;

pub fn read_par() -> u64 {
    let par: u64;
    // SAFETY: a read of PAR_EL1, which changes nothing.
    unsafe { asm!("mrs {0}, par_el1", out(reg) par, options(nomem, nostack, preserves_flags)) };
    par
}

pub fn write_par(par: u64) {
    // SAFETY: PAR_EL1 steers nothing: it holds the last answer of an AT until
    // the next. The return from the exception synchronizes the write.
    unsafe { asm!("msr par_el1, {0}", in(reg) par, options(nomem, nostack, preserves_flags)) };
}
