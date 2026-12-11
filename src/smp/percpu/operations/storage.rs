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

//! The per-CPU blocks, one per possible CPU, and the setup that points
//! each CPU at its own block.

use super::super::types::PerCpuData;
use crate::smp::MAX_CPUS;

pub(super) static mut PERCPU_DATA: [PerCpuData; MAX_CPUS] = [const { PerCpuData::new() }; MAX_CPUS];

// GS_BASE and KERNEL_GS_BASE: kernel code runs with GS_BASE pointing at
// the block of its CPU, so `gs:[off]` reads it directly, and with
// KERNEL_GS_BASE at 0. `swapgs` exchanges the two on every change of
// privilege, so user mode sees GS_BASE 0 and never the kernel pointer:
//   - kernel mode:  GS_BASE = PerCpuData,  KERNEL_GS_BASE = 0
//   - user mode:    GS_BASE = 0,           KERNEL_GS_BASE = PerCpuData
// User thread-local storage uses `fs:`, set per thread by `arch_prctl`;
// a user `gs:` is not supported. Every CPL=3 entry and exit path does
// the matching swapgs: `jump_to_usermode`, `return_to_usermode_asm`,
// `restore_user_context_iretq`, `sysret_to_usermode`, `syscall_entry_asm`
// (entry and exit) and the per-vector trap trampolines (`timer_trampoline`).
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
