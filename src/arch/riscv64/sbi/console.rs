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

//! The legacy SBI console: `console_putchar` and `console_getchar` through
//! `ecall` extensions 0x01 and 0x02.

use core::arch::asm;

pub fn console_putchar(c: u8) {
    // SAFETY: the legacy CONSOLE_PUTCHAR call (EID 0x01) only writes a byte
    // to the firmware console. a7 and a0 are named operands, and the firmware
    // may change a0 (declared clobbered), so no live value sits in either.
    unsafe {
        asm!("ecall", in("a7") 0x01usize, inout("a0") c as usize => _, options(nostack));
    }
}

pub fn console_getchar() -> Option<u8> {
    let ret: isize;
    // SAFETY: the legacy CONSOLE_GETCHAR call (EID 0x02) only reads a byte
    // from the firmware console into a0; a7 and a0 are named operands.
    unsafe {
        asm!("ecall", in("a7") 0x02usize, lateout("a0") ret, options(nostack));
    }
    if ret >= 0 {
        Some(ret as u8)
    } else {
        None
    }
}
