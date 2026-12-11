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

//! `inb` and `outb`: raw x86 port I/O used by the PIT calibration.

/// # Safety
/// `port` belongs to the caller: the PIT and its gate during calibration, nothing another
/// driver drives.
#[inline(always)]
pub unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    // SAFETY: one IN or OUT on `port`, which the caller owns (the contract of this function);
    // it touches no memory.
    unsafe {
        core::arch::asm!("in al, dx", out("al") value, in("dx") port, options(nostack, preserves_flags, nomem))
    };
    value
}

/// # Safety
/// `port` belongs to the caller: the PIT and its gate during calibration, nothing another
/// driver drives.
#[inline(always)]
pub unsafe fn outb(port: u16, value: u8) {
    // SAFETY: one IN or OUT on `port`, which the caller owns (the contract of this function);
    // it touches no memory.
    unsafe {
        core::arch::asm!("out dx, al", in("al") value, in("dx") port, options(nostack, preserves_flags, nomem))
    };
}
