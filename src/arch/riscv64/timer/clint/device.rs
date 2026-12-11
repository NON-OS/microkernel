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

//! `Clint`: the MMIO window of a CLINT with bounded per-hart MSIP and MTIMECMP
//! access, MTIME reads and IPI set, clear and pending checks.

use core::ptr::{read_volatile, write_volatile};

use super::constants::{HARTS, MSIP_BASE, MTIME, MTIMECMP_BASE};

/// The CLINT at `base`: the MMIO window `set_clint_base` vouched for, or
/// the platform default, mapped device memory for the life of the kernel.
pub struct Clint {
    base: u64,
}

impl Clint {
    /// # Safety
    /// `base` is the MMIO window of the CLINT, mapped as device memory for as
    /// long as the value is used.
    pub const unsafe fn new(base: u64) -> Self {
        Self { base }
    }

    /// The MSIP word of `hart`, or none past the hart count of the CLINT.
    fn msip(&self, hart: usize) -> Option<*mut u32> {
        (hart < HARTS).then(|| (self.base + MSIP_BASE + hart as u64 * 4) as *mut u32)
    }

    /// The MTIMECMP word of `hart`, or none past the hart count of the CLINT.
    fn mtimecmp(&self, hart: usize) -> Option<*mut u64> {
        (hart < HARTS).then(|| (self.base + MTIMECMP_BASE + hart as u64 * 8) as *mut u64)
    }

    pub fn mtime(&self) -> u64 {
        // SAFETY: MTIME lies at a fixed offset in the CLINT window, mapped
        // device memory per `new` contract; an aligned volatile load.
        unsafe { read_volatile((self.base + MTIME) as *const u64) }
    }

    pub fn set_mtimecmp(&self, hart: usize, value: u64) {
        if let Some(p) = self.mtimecmp(hart) {
            // SAFETY: `p` is the MTIMECMP word of hart, inside the CLINT window
            // (hart below HARTS) mapped per `new` contract; aligned.
            unsafe { write_volatile(p, value) }
        }
    }

    pub fn get_mtimecmp(&self, hart: usize) -> u64 {
        match self.mtimecmp(hart) {
            // SAFETY: as in set_mtimecmp; a volatile load.
            Some(p) => unsafe { read_volatile(p) },
            None => u64::MAX,
        }
    }

    pub fn send_ipi(&self, hart: usize) {
        if let Some(p) = self.msip(hart) {
            // SAFETY: `p` is the MSIP word of hart, inside the CLINT window (hart
            // below HARTS) mapped per `new` contract; aligned.
            unsafe { write_volatile(p, 1) }
        }
    }

    pub fn clear_ipi(&self, hart: usize) {
        if let Some(p) = self.msip(hart) {
            // SAFETY: the MSIP word, as in send_ipi.
            unsafe { write_volatile(p, 0) }
        }
    }

    pub fn is_ipi_pending(&self, hart: usize) -> bool {
        match self.msip(hart) {
            // SAFETY: as in send_ipi; a volatile load.
            Some(p) => unsafe { read_volatile(p) != 0 },
            None => false,
        }
    }
}
