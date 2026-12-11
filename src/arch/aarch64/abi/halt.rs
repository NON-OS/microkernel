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

//! Halt for `ArchOps`: masks D, A, I and F in DAIF, then waits in WFI for good.

use core::arch::asm;

#[inline(always)]
pub(super) fn halt() -> ! {
    // SAFETY: masking D, A, I and F only stops exceptions being taken; this
    // CPU then waits for good, so nothing depends on them.
    unsafe {
        asm!("msr daifset, #0xf", options(nostack));
    }
    loop {
        // SAFETY: WFI only waits for an interrupt; it touches no memory and no register.
        unsafe {
            asm!("wfi", options(nomem, nostack));
        }
    }
}
