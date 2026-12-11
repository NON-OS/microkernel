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

//! Reads MPIDR_EL1, the register that holds the affinity of this CPU.

use core::arch::asm;

pub fn mpidr() -> u64 {
    let value: u64;
    // SAFETY: an MRS of MPIDR_EL1, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, mpidr_el1", out(reg) value, options(nostack));
    }
    value
}
