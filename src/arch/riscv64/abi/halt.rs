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

//! `halt`: clears `sstatus.SIE` and waits in `wfi` forever.

use core::arch::asm;

#[inline(always)]
pub(super) fn halt() -> ! {
    // SAFETY: clearing sstatus.SIE only stops this hart taking interrupts;
    // it then halts for good, so nothing depends on them.
    unsafe {
        asm!("csrci sstatus, 2", options(nostack));
    }
    loop {
        // SAFETY: WFI only waits for an interrupt; it touches no memory and no register.
        unsafe {
            asm!("wfi", options(nomem, nostack));
        }
    }
}
