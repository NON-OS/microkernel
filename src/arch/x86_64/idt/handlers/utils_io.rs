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

//! Handler helpers: `read_cr2`, `send_eoi` for the 8259 PIC pair, `outb`,
//! `inb`, and `io_wait` through POST port 0x80.

use crate::arch::x86_64::idt::constants::{PIC1_COMMAND, PIC2_COMMAND, PIC_EOI};
use core::arch::asm;

#[inline]
pub(crate) fn read_cr2() -> u64 {
    let value: u64;
    // SAFETY: a MOV from CR2 at ring 0 copies the register; it changes no state.
    unsafe {
        asm!("mov {}, cr2", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

pub(crate) fn send_eoi(irq: u8) {
    // SAFETY: a non-specific EOI on the 8259 command ports only ends the
    // in-service interrupt; no memory touched.
    unsafe {
        if irq >= 8 {
            outb(PIC2_COMMAND, PIC_EOI);
        }
        outb(PIC1_COMMAND, PIC_EOI);
    }
}

/// # Safety
/// `port` belongs to the caller: the 8259 pair or the POST port, nothing another driver drives.
#[inline]
pub(crate) unsafe fn outb(port: u16, value: u8) {
    // SAFETY: one IN or OUT on `port`, which the caller owns (the contract of this function);
    // it touches no memory.
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") value, options(nomem, nostack, preserves_flags))
    };
}

/// # Safety
/// `port` belongs to the caller: the 8259 pair or the POST port, nothing another driver drives.
#[inline]
pub(crate) unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    // SAFETY: one IN or OUT on `port`, which the caller owns (the contract of this function);
    // it touches no memory.
    unsafe {
        asm!("in al, dx", in("dx") port, out("al") value, options(nomem, nostack, preserves_flags))
    };
    value
}

#[inline]
pub(crate) fn io_wait() {
    // SAFETY: port 0x80 is the POST diagnostic port, which no device the
    // kernel drives decodes; a write there only spends an I/O cycle.
    unsafe {
        outb(0x80, 0);
    }
}
