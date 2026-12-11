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

//! `PerCpuGdt::load`: loads the GDT with `lgdt`, reloads the segment
//! registers and loads the task register with the TSS selector.

use super::percpu_struct::PerCpuGdt;
use crate::arch::x86_64::gdt::constants::SEL_TSS;
use crate::arch::x86_64::gdt::error::GdtError;
use crate::arch::x86_64::gdt::segments::reload_segments_internal;
use crate::arch::x86_64::gdt::table::GdtPtr;
use core::arch::asm;

impl PerCpuGdt {
    /// Loads this GDT and its TSS on the calling CPU.
    ///
    /// # Safety
    /// `self` stays where it is for as long as the CPU runs (a static), as
    /// GDTR and TR keep pointing into it, and its TSS stacks are mapped.
    pub unsafe fn load(&self) -> Result<(), GdtError> {
        // SAFETY: the contract of this fn. LGDT reads the descriptor from a live
        // local; the segment reload follows straight after, and LTR marks
        // the TSS descriptor busy, touching only the GDT this CPU now uses.
        unsafe {
            if !self.initialized {
                return Err(GdtError::NotInitialized);
            }
            let gdt_ptr = GdtPtr::from_gdt(&self.gdt);
            asm!("lgdt [{}]", in(reg) &gdt_ptr, options(readonly, nostack, preserves_flags));
            reload_segments_internal();
            asm!("ltr {:x}", in(reg) SEL_TSS, options(nomem, nostack, preserves_flags));
            Ok(())
        }
    }
}
