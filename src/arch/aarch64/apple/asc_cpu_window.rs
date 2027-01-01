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

//! An ASC window as `asc_cpu::CpuRegs`: 32-bit registers in a window the
//! boot mapped as device memory (`mmu::boot_devices`).

use core::arch::asm;
use core::ptr::{read_volatile, write_volatile};

use super::asc_cpu::{CpuReg, CpuRegs, CPU_WINDOW_LEN};
use crate::arch::aarch64::mmu::pointer::mapped;

pub struct AscCpuWindow {
    va: u64,
}

impl AscCpuWindow {
    /// The ASC window mapped at virtual `va`, `len` bytes long; None if it
    /// is shorter than the registers reached through it.
    ///
    /// # Safety
    ///
    /// `va` maps `len` bytes of the ASC registers as device memory for as
    /// long as the returned value is used.
    pub unsafe fn new(va: u64, len: u64) -> Option<Self> {
        (len >= CPU_WINDOW_LEN && va.is_multiple_of(4)).then_some(Self { va })
    }
}

impl CpuRegs for AscCpuWindow {
    fn read(&self, r: CpuReg) -> u32 {
        // SAFETY: `new` contract maps CPU_WINDOW_LEN bytes at `va`, and a
        // `CpuReg` is only one of the aligned registers inside it.
        unsafe { read_volatile(mapped::<u32>(self.va, r.offset())) }
    }

    fn write(&self, r: CpuReg, value: u32) {
        // SAFETY: the same window and bounds as for `read`.
        unsafe { write_volatile(mapped::<u32>(self.va, r.offset()), value) }
    }

    fn barrier(&self) {
        // SAFETY: a store barrier over the whole system; it touches no memory
        // and no register. The tables of the DART are memory, the DART and
        // the ASC are two devices, so an outer shareable order is not enough.
        unsafe { asm!("dsb st", options(nostack, preserves_flags)) }
    }
}
