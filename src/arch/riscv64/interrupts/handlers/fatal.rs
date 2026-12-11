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

//! `fatal`: masks interrupts on this hart and halts it for good.

use crate::arch::riscv64::cpu;

pub(super) fn fatal() -> ! {
    // SAFETY: clearing sstatus.SIE only stops this hart taking interrupts;
    // it then halts for good, so nothing depends on them.
    unsafe {
        core::arch::asm!("csrci sstatus, 2", options(nostack));
    }
    cpu::halt()
}
