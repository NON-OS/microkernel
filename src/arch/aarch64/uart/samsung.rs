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

//! The console UART of Apple silicon, a Samsung S5L-style part. iBoot leaves it
//! enabled at its own speed, so the kernel only moves bytes, one at a time
//! through the holding registers as m1n1 does, and never reprograms it.

use core::ptr::{read_volatile, write_volatile};

use super::samsung_status::{rx_ready, tx_ready, URXH, UTRSTAT, UTXH};
use crate::arch::aarch64::mmu::pointer::device;

pub(crate) struct Samsung {
    base: u64,
}

impl Samsung {
    pub(crate) fn new(base: u64) -> Self {
        Self { base }
    }

    fn read_reg(&self, offset: u64) -> u32 {
        // SAFETY: `base` is the console window the boot path mapped as device
        // memory, and every offset here lies inside the 16 KiB of the UART.
        unsafe { read_volatile(device::<u32>(self.base, offset)) }
    }

    fn write_reg(&self, offset: u64, value: u32) {
        // SAFETY: the same window and bounds as for `read_reg`.
        unsafe { write_volatile(device::<u32>(self.base, offset), value) }
    }

    pub(crate) fn tx_ready(&self) -> bool {
        tx_ready(self.read_reg(UTRSTAT))
    }

    pub(crate) fn send(&self, byte: u8) {
        self.write_reg(UTXH, u32::from(byte));
    }

    pub(crate) fn receive(&self) -> Option<u8> {
        if !rx_ready(self.read_reg(UTRSTAT)) {
            return None;
        }
        Some((self.read_reg(URXH) & 0xff) as u8)
    }
}
