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

use core::sync::atomic::Ordering;

use super::types::PerCpuData;
use crate::smp::{cpu_id, MAX_CPUS};

static mut PERCPU_DATA: [PerCpuData; MAX_CPUS] = {
    const INIT: PerCpuData = PerCpuData::new();
    [INIT; MAX_CPUS]
};

// GS_BASE / KERNEL_GS_BASE policy:
//
// Kernel runs with `GS_BASE = &PerCpuData[cpu_id]` so `gs:[off]` from
// kernel code reads the per-CPU record directly. `KERNEL_GS_BASE` is
// the value `swapgs` will swap *into* GS_BASE; we keep it at zero so
// that on every user-mode entry (`swapgs ; iretq` or `swapgs ;
// sysretq`) the user observes a sanitized GS_BASE = 0 and never the
// kernel PerCpuData pointer. On every kernel re-entry from user mode
// the trap/SYSCALL path performs `swapgs`, restoring `GS_BASE` =
// PerCpuData and stashing 0 in `KERNEL_GS_BASE`. Net result:
//   - kernel mode:  GS_BASE = PerCpuData,  KERNEL_GS_BASE = 0
//   - user mode:    GS_BASE = 0,           KERNEL_GS_BASE = PerCpuData
//
// User-side TLS via `gs:` is intentionally unsupported in this slice;
// userland threading uses `fs:` (set per-thread by `arch_prctl`) for
// thread-local storage. A future patch may allow capsule-supplied
// user GS by routing it through a dedicated syscall and writing the
// value into `KERNEL_GS_BASE` while we are in kernel mode (the user-
// visible value lands on the next swapgs).
//
// Every CPL=3 entry/exit path is responsible for the matching swapgs:
//   `jump_to_usermode`, `return_to_usermode_asm`,
//   `restore_user_context_iretq`, `sysret_to_usermode`,
//   `syscall_entry_asm` (entry+exit), and the per-vector trap-entry
//   trampolines (today: `timer_trampoline`).
pub fn init_bsp() {
    // SAFETY: Single-threaded BSP initialization
    unsafe {
        let data = &mut PERCPU_DATA[0];
        data.self_ptr = data as *const PerCpuData as u64;
        data.cpu_id = 0;
        data.apic_id = crate::arch::interrupt_controller::local_id();

        // SAFETY: `data` is the block of this CPU, held in a static that lives
        // for the whole run.
        crate::arch::set_percpu_base(data.self_ptr);
    }
}

pub fn init_ap(cpu_id: usize) {
    if cpu_id >= MAX_CPUS {
        return;
    }

    // SAFETY: Each AP initializes only its own per-CPU data
    unsafe {
        let data = &mut PERCPU_DATA[cpu_id];
        data.self_ptr = data as *const PerCpuData as u64;
        data.cpu_id = cpu_id as u32;
        data.apic_id = crate::arch::interrupt_controller::local_id();

        // SAFETY: `data` is the block of this CPU, held in a static that lives
        // for the whole run.
        crate::arch::set_percpu_base(data.self_ptr);
    }
}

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
    // SAFETY: Modifying the data of current CPU only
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
