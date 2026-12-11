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

//! Full-system barriers: DMB SY for memory order, ISB for the instruction
//! stream and DSB SY for completion.

use core::arch::asm;

pub fn memory_barrier() {
    // SAFETY: DMB only orders memory accesses; it writes nothing.
    unsafe {
        asm!("dmb sy", options(nostack));
    }
}

pub fn instruction_barrier() {
    // SAFETY: ISB only resynchronizes the instruction stream of this core; it writes nothing.
    unsafe {
        asm!("isb", options(nostack));
    }
}

pub fn data_sync_barrier() {
    // SAFETY: a DSB only waits for earlier memory accesses to complete; it writes nothing.
    unsafe {
        asm!("dsb sy", options(nostack));
    }
}
