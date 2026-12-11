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

//! 8259 port I/O for the PIC driver: unsafe `inb` and `outb` over ports the
//! driver owns, and `io_wait` through POST port 0x80.

#[inline(always)]
/// # Safety
/// `port` is one this driver owns, and reading it has no effect the
/// caller is not ready for.
pub(crate) unsafe fn inb(port: u16) -> u8 {
    // SAFETY: IN at ring 0 reads one port into AL and touches no memory;
    // which port, and what reading it does, is the contract of the caller.
    unsafe {
        let value: u8;
        core::arch::asm!(
            "in al, dx",
            out("al") value,
            in("dx") port,
            options(nomem, nostack, preserves_flags)
        );
        value
    }
}

#[inline(always)]
/// # Safety
/// `port` is one this driver owns, and `value` puts its device in a state
/// the caller is ready for.
pub(crate) unsafe fn outb(port: u16, value: u8) {
    // SAFETY: OUT at ring 0 writes AL to one port and touches no memory;
    // which port, and what the write does, is the contract of the caller.
    unsafe {
        core::arch::asm!(
            "out dx, al",
            in("al") value,
            in("dx") port,
            options(nomem, nostack, preserves_flags)
        );
    }
}

#[inline(always)]
pub(crate) fn io_wait() {
    // SAFETY: port 0x80 is the POST diagnostic port, which no device the
    // kernel drives decodes; a write there only spends an I/O cycle.
    unsafe {
        outb(0x80, 0);
    }
}
