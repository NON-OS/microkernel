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

//! Per-CPU TSS stack slots: set and get RSP0 (`set_kernel_stack`) and the
//! IST entries, under the rule that only the owning CPU writes its TSS.

use crate::arch::x86_64::gdt::constants::MAX_CPUS;
use crate::arch::x86_64::gdt::error::GdtError;
use crate::arch::x86_64::gdt::state::*;
use crate::arch::x86_64::gdt::tss_struct::Tss;
use core::ptr::addr_of_mut;

/*
 * Who touches a TSS: its own CPU, at a context switch (RSP0) or at its
 * bring-up before it runs anything else (IST); the boot CPU reads its own
 * during boot, and the user-entry audit reads the TSS of the CPU it runs
 * on. So no read of the TSS of a CPU overlaps a write to it, and two CPUs never
 * touch the same element.
 */

/// The TSS of `cpu_id`: those of the BSP, or AP_GDTS[cpu_id - 1].
fn tss(cpu_id: u32) -> Result<*mut Tss, GdtError> {
    if cpu_id as usize >= MAX_CPUS {
        return Err(GdtError::InvalidCpuId);
    }
    // SAFETY: addr_of_mut! forms raw pointers to the statics, no reference;
    // index cpu_id - 1 < MAX_CPUS - 1 is inside AP_GDTS (checked above).
    Ok(unsafe {
        if cpu_id == 0 {
            addr_of_mut!(BSP_GDT.tss)
        } else {
            addr_of_mut!(AP_GDTS[cpu_id as usize - 1].tss)
        }
    })
}

/// # Safety
/// Runs on CPU `cpu_id` (or before it starts), and `rsp` is the top of a
/// kernel stack that stays mapped while that CPU may trap from ring 3.
pub unsafe fn set_kernel_stack(cpu_id: u32, rsp: u64) -> Result<(), GdtError> {
    let t = tss(cpu_id)?;
    // SAFETY: the TSS of the calling CPU (this fn contract), which no
    // other CPU writes or reads meanwhile (the rule above).
    unsafe { (*t).set_rsp0(rsp) };
    Ok(())
}

pub fn get_kernel_stack(cpu_id: u32) -> Result<u64, GdtError> {
    let t = tss(cpu_id)?;
    // SAFETY: a read of one TSS field; by the rule above no write to this
    // TSS overlaps it.
    Ok(unsafe { (*t).rsp0() })
}

/// # Safety
/// As set_kernel_stack, with `stack_top` the top of a stack reserved for
/// that IST slot.
pub unsafe fn set_ist(cpu_id: u32, ist_index: usize, stack_top: u64) -> Result<(), GdtError> {
    let t = tss(cpu_id)?;
    // SAFETY: as in set_kernel_stack; set_ist checks the slot index.
    unsafe { (*t).set_ist(ist_index, stack_top) }
}

pub fn get_ist(cpu_id: u32, ist_index: usize) -> Result<u64, GdtError> {
    let t = tss(cpu_id)?;
    // SAFETY: as in get_kernel_stack; get_ist checks the slot index.
    unsafe { (*t).get_ist(ist_index) }
}
