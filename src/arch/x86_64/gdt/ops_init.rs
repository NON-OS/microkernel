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

//! GDT bring-up: `init` builds and loads the boot CPU GDT and TSS once
//! (a racing caller waits then gets `AlreadyInitialized`); `init_ap` does
//! the same for the slot of one application processor.

use crate::arch::x86_64::gdt::constants::MAX_CPUS;
use crate::arch::x86_64::gdt::error::GdtError;
use crate::arch::x86_64::gdt::state::*;
use core::ptr::addr_of_mut;
use core::sync::atomic::Ordering;

pub fn init() -> Result<(), GdtError> {
    if !INITIALIZING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
        while !INITIALIZED.load(Ordering::Acquire) {
            core::hint::spin_loop();
        }
        return Err(GdtError::AlreadyInitialized);
    }
    // SAFETY: the compare-exchange above makes this the one path to BSP_GDT
    // and BSP_STACKS, statics that live for the whole run; load points GDTR
    // and TR at the static, which never moves.
    unsafe {
        let gdt = addr_of_mut!(BSP_GDT);
        // SAFETY: `BSP_STACKS` is a static that lives for
        // the whole run and belongs to this CPU alone; the compare-exchange
        // above makes this the only path that reaches it.
        let stacks = &*addr_of_mut!(BSP_STACKS);
        (*gdt).init(0, stacks);
        (*gdt).load()?;
        GDT_LOADS.fetch_add(1, Ordering::Relaxed);
        TSS_LOADS.fetch_add(1, Ordering::Relaxed);
        CPU_COUNT.store(1, Ordering::Release);
    }
    INITIALIZED.store(true, Ordering::Release);
    Ok(())
}

// cpu_id 0 is the BSP slot (held by `init()`); reject it here.
/// # Safety
/// Runs on AP `cpu_id` itself, once, at its bring-up.
pub unsafe fn init_ap(cpu_id: u32) -> Result<(), GdtError> {
    if cpu_id == 0 || cpu_id as usize >= MAX_CPUS {
        return Err(GdtError::InvalidCpuId);
    }
    // SAFETY: the caller runs of this fn on AP `cpu_id`, whose slot of AP_GDTS and
    // AP_STACKS (statics, idx < MAX_CPUS - 1) no other CPU touches; load
    // points GDTR and TR at that static slot.
    unsafe {
        let idx = cpu_id as usize - 1;
        let gdts = addr_of_mut!(AP_GDTS);
        // SAFETY: `idx` is the slot of this AP, handed out
        // once by the BSP and never reused, so no other CPU touches it.
        let stacks = &(*addr_of_mut!(AP_STACKS))[idx];
        (*gdts)[idx].init(cpu_id, stacks);
        (*gdts)[idx].load()?;
        GDT_LOADS.fetch_add(1, Ordering::Relaxed);
        TSS_LOADS.fetch_add(1, Ordering::Relaxed);
        CPU_COUNT.fetch_add(1, Ordering::Release);
    }
    Ok(())
}

#[inline]
pub fn is_initialized() -> bool {
    INITIALIZED.load(Ordering::Acquire)
}
