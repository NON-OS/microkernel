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

//! GICR_IPRIORITYR: a byte write of one SGI or the priority of PPI on this
//! redistributor.

use core::ptr::write_volatile;

use super::constants::GICR_IPRIORITYR;
use super::device::GicRedistributor;
use crate::arch::aarch64::mmu::pointer::device;

impl GicRedistributor {
    pub fn set_priority(&self, irq: u32, priority: u8) {
        if irq < 32 {
            let addr = device::<u8>(self.base, GICR_IPRIORITYR + irq as u64);
            // SAFETY: the SGI page of this frame (new invariant), at the byte
            // for `irq` inside GICR_IPRIORITYR (irq < 32, checked).
            unsafe {
                write_volatile(addr, priority);
            }
        }
    }
}
