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

//! An ASC mailbox window as `asc_mailbox::AscRegs`: registers in a window
//! the kernel mapped as device memory for itself alone (`memory::mmio`)
//! and keeps for as long as the mailbox is used.

use core::arch::asm;
use core::ptr::{read_volatile, write_volatile};

use super::asc_mailbox::{AscReg, AscRegs, WINDOW_LEN};
use crate::arch::aarch64::mmu::pointer::mapped;

#[derive(Clone, Copy, Debug)]
pub struct AscWindow {
    va: u64,
}

impl AscWindow {
    /// The mailbox window mapped at virtual `va`, `len` bytes long; None if
    /// it is shorter than the registers the mailbox uses.
    ///
    /// # Safety
    ///
    /// `va` maps `len` bytes of the mailbox registers as device memory
    /// for as long as any copy of the returned value is used.
    pub unsafe fn new(va: u64, len: u64) -> Option<Self> {
        (len >= WINDOW_LEN && va.is_multiple_of(8)).then_some(Self { va })
    }
}

impl AscRegs for AscWindow {
    fn read32(&self, r: AscReg) -> u32 {
        // SAFETY: `new` contract maps WINDOW_LEN bytes at `va`, and an
        // `AscReg` is only one of the six registers inside of asc_mailbox it.
        unsafe { read_volatile(mapped::<u32>(self.va, r.offset())) }
    }

    fn read64(&self, r: AscReg) -> u64 {
        // SAFETY: as `read32` reason, and the message words are 8-byte
        // aligned in a window `new` held to 8-byte alignment.
        unsafe { read_volatile(mapped::<u64>(self.va, r.offset())) }
    }

    fn write64(&self, r: AscReg, value: u64) {
        // SAFETY: as `read32` reason, and the message words are 8-byte
        // aligned in a window `new` held to 8-byte alignment.
        unsafe { write_volatile(mapped::<u64>(self.va, r.offset()), value) }
    }

    fn barrier(&self) {
        // SAFETY: a store barrier over the outer shareable domain, which the
        // the DMA of the coprocessor is in; it touches no memory and no register.
        unsafe { asm!("dmb oshst", options(nostack, preserves_flags)) }
    }
}
