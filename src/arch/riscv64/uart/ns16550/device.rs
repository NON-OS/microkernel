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

//! `Ns16550`: a 16550 at an MMIO base, with volatile byte register read
//! and write.

use core::ptr::{read_volatile, write_volatile};

pub struct Ns16550 {
    base: u64,
}

impl Ns16550 {
    /// The 16550 at `base`. Every caller passes uart_base(): QEMU virt
    /// window, or the caller of the one init_uart vouched for.
    pub(in crate::arch) fn new(base: u64) -> Self {
        Self { base }
    }

    pub(crate) fn read_reg(&self, offset: u64) -> u8 {
        // SAFETY: `base` is a 16550 window (the invariant of new) and `offset` one
        // of its eight byte registers, which the driver names as constants.
        unsafe { read_volatile((self.base + offset) as *const u8) }
    }

    pub(crate) fn write_reg(&self, offset: u64, value: u8) {
        // SAFETY: the same window and register offsets as read_reg.
        unsafe { write_volatile((self.base + offset) as *mut u8, value) }
    }
}
