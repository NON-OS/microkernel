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

//! One the register window of AMD IOMMU, mapped uncached over the base IVRS gave.

use super::regs::WINDOW;
use crate::memory::addr::PhysAddr;

#[derive(Debug, Clone, Copy)]
pub struct Unit {
    base_va: u64,
    base_pa: u64,
}

impl Unit {
    /// Map the unit `WINDOW` bytes. `None` when the mapper refuses.
    pub fn map(base_pa: u64) -> Option<Self> {
        let va = crate::memory::mmio::map_device_memory(PhysAddr::new(base_pa), WINDOW).ok()?;
        Some(Self { base_va: va.as_u64(), base_pa })
    }

    pub const fn base_pa(&self) -> u64 {
        self.base_pa
    }

    /// `None` for an offset outside the window, which no caller here asks
    /// for; a wrong constant then reads as a failed register, not a stray
    /// access.
    pub fn read64(&self, offset: usize) -> Option<u64> {
        if offset > WINDOW - 8 || offset % 8 != 0 {
            return None;
        }
        // SAFETY: the check above puts the qword inside the uncached window
        // `map` made over the registers of this unit, which is never unmapped,
        // and aligns it.
        Some(unsafe { core::ptr::read_volatile((self.base_va as usize + offset) as *const u64) })
    }

    /// # Safety
    /// Writing an IOMMU register changes how devices reach memory; the caller
    /// owns the sequencing the spec requires around it.
    /// Every caller passes a register constant; one outside the window or
    /// misaligned is a bug in this module and stops here rather than
    /// vanishing.
    pub unsafe fn write64(&self, offset: usize, value: u64) {
        assert!(offset <= WINDOW - 8 && offset % 8 == 0);
        // SAFETY: the assert puts the qword inside the uncached window `map`
        // made, which is never unmapped, and aligns it; what the write does
        // to the unit is the contract of the caller above.
        unsafe { core::ptr::write_volatile((self.base_va as usize + offset) as *mut u64, value) }
    }
}
