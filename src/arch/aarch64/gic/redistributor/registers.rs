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

//! Volatile 32-bit and 64-bit accessors for a redistributor frame
//! registers, by offset from its RD_base.

use core::ptr::{read_volatile, write_volatile};

use super::device::GicRedistributor;
use crate::arch::aarch64::mmu::pointer::device;

impl GicRedistributor {
    pub(super) fn read_reg(&self, offset: u64) -> u32 {
        let addr = device::<u32>(self.base, offset);
        // SAFETY: `base` is the RD_base of this frame (new invariant), mapped as
        // device memory, and `offset` is one of its register offsets, passed
        // as named constants within the frame.
        unsafe { read_volatile(addr) }
    }

    pub(super) fn write_reg(&self, offset: u64, value: u32) {
        let addr = device::<u32>(self.base, offset);
        // SAFETY: `base` is the RD_base of this frame (new invariant), mapped as
        // device memory, and `offset` is one of its register offsets, passed
        // as named constants within the frame.
        unsafe {
            write_volatile(addr, value);
        }
    }

    pub(super) fn read_reg64(&self, offset: u64) -> u64 {
        let addr = device::<u64>(self.base, offset);
        // SAFETY: `base` is the RD_base of this frame (new invariant), mapped as
        // device memory, and `offset` is one of its register offsets, passed
        // as named constants within the frame.
        unsafe { read_volatile(addr) }
    }

    pub(super) fn write_reg64(&self, offset: u64, value: u64) {
        let addr = device::<u64>(self.base, offset);
        // SAFETY: `base` is the RD_base of this frame, mapped as device memory at
        // boot, and `offset` is one of its 64-bit registers.
        unsafe { write_volatile(addr, value) }
    }
}
