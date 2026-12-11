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

//! Reading and writing the block of the current CPU: its kernel stack,
//! current process and thread, and active address space id.

use core::sync::atomic::Ordering;

use super::super::types::PerCpuData;
use super::storage::PERCPU_DATA;
use crate::smp::{cpu_id, MAX_CPUS};

#[inline]
pub fn current() -> &'static PerCpuData {
    // SAFETY: cpu_id returns valid index, data is initialized
    unsafe { &PERCPU_DATA[cpu_id()] }
}

pub fn get(id: usize) -> Option<&'static PerCpuData> {
    if id < MAX_CPUS {
        // SAFETY: Index is bounds-checked
        unsafe { Some(&PERCPU_DATA[id]) }
    } else {
        None
    }
}

pub fn set_kernel_stack(stack_top: u64) {
    // SAFETY: only the block of the current CPU is written, by that CPU
    unsafe {
        PERCPU_DATA[cpu_id()].kernel_stack_top = stack_top;
    }
}

#[inline]
pub fn kernel_stack() -> u64 {
    current().kernel_stack_top
}

#[inline]
pub fn current_process() -> u64 {
    current().current_process.load(Ordering::Acquire)
}

#[inline]
pub fn current_thread() -> u64 {
    current().current_thread.load(Ordering::Acquire)
}

/// Record the address-space id this CPU has just installed in CR3.
/// `paging::manager::switch_address_space` calls this so the TLB
/// shootdown broadcaster can filter target CPUs by asid.
pub fn set_active_asid(asid: u32) {
    current().active_asid.store(asid, Ordering::Release);
}

#[inline]
pub fn active_asid() -> u32 {
    current().active_asid.load(Ordering::Acquire)
}
