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

//! The register window of a DART as `unit::DartRegs`: registers in a window the
//! kernel mapped as device memory for itself alone (`memory::mmio`) and
//! keeps for as long as the DART is used.

use core::ptr::{read_volatile, write_volatile};

use super::regs::WINDOW_LEN;
use super::unit::DartRegs;
use crate::arch::aarch64::mmu::pointer::mapped;

#[derive(Clone, Copy, Debug)]
pub struct DartWindow {
    va: u64,
}

impl DartWindow {
    /// The DART window mapped at virtual `va`, `len` bytes long; None if it
    /// is shorter than the registers of 256 streams.
    ///
    /// # Safety
    ///
    /// `va` maps `len` bytes of the DART registers as device memory for
    /// as long as any copy of the returned value is used.
    pub unsafe fn new(va: u64, len: u64) -> Option<Self> {
        (len >= WINDOW_LEN && va % 4 == 0).then_some(Self { va })
    }
}

impl DartRegs for DartWindow {
    fn read32(&self, offset: u64) -> u32 {
        // SAFETY: `new` contract, and every offset `unit` and `regs` use
        // is a 4-byte aligned register below WINDOW_LEN.
        unsafe { read_volatile(mapped::<u32>(self.va, offset)) }
    }

    fn write32(&self, offset: u64, value: u32) {
        // SAFETY: `new` contract, and every offset `unit` and `regs` write
        // is a 4-byte aligned register below WINDOW_LEN.
        unsafe { write_volatile(mapped::<u32>(self.va, offset), value) }
    }
}
