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

//! `shutdown`, the legacy SBI power-off, and `system_reset`, the SRST call;
//! neither returns.

use core::arch::asm;

pub fn shutdown() -> ! {
    // SAFETY: the legacy SHUTDOWN call powers the machine off and does not
    // return; nothing after it runs.
    unsafe {
        asm!("li a7, 0x08", "ecall", options(noreturn));
    }
}

pub fn system_reset(reset_type: u32, reason: u32) -> ! {
    // SAFETY: SRST resets or powers off the system and does not return;
    // nothing after it runs.
    unsafe {
        asm!(
            "ecall",
            in("a7") 0x5352_5354usize,
            in("a6") 0usize,
            in("a0") reset_type as usize,
            in("a1") reason as usize,
            options(noreturn)
        );
    }
}
