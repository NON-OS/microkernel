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

//! GICD_IPRIORITYR and GICD_ITARGETSR: byte writes of one interrupt
//! priority and GICv2 CPU target mask, ignored past INTID 1019.

use core::ptr::write_volatile;

use super::constants::{GICD_IPRIORITYR, GICD_ITARGETSR};
use super::device::GicDistributor;
use crate::arch::aarch64::mmu::pointer::device;

impl GicDistributor {
    /// GIC interrupt ids stop at 1019; GICD_IPRIORITYR and GICD_ITARGETSR
    /// hold one byte for each, so a larger id is ignored, not written past.
    pub fn set_priority(&self, irq: u32, priority: u8) {
        if irq >= 1020 {
            return;
        }
        let addr = device::<u8>(self.base, GICD_IPRIORITYR + irq as u64);
        // SAFETY: the distributor window (new invariant), at the byte for
        // `irq` inside GICD_IPRIORITYR (irq < 1020, checked).
        unsafe {
            write_volatile(addr, priority);
        }
    }

    pub fn set_target(&self, irq: u32, target: u8) {
        if irq >= 1020 {
            return;
        }
        let addr = device::<u8>(self.base, GICD_ITARGETSR + irq as u64);
        // SAFETY: the distributor window (new invariant), at the byte for
        // `irq` inside GICD_ITARGETSR (irq < 1020, checked).
        unsafe {
            write_volatile(addr, target);
        }
    }
}
