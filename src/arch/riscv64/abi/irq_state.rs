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

//! `enabled`: whether `sstatus.SIE` is set, so this hart takes interrupts.

use core::arch::asm;

#[inline(always)]
pub(super) fn enabled() -> bool {
    let sstatus: usize;
    // SAFETY: a CSRR of sstatus, readable in S-mode; the read changes no state.
    unsafe {
        asm!("csrr {}, sstatus", out(reg) sstatus, options(nostack));
    }
    sstatus & (1 << 1) != 0
}
