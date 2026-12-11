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

use alloc::sync::Arc;
use core::sync::atomic::Ordering;

use crate::arch::x86_64::gdt;
use crate::memory::paging::manager::api::switch_to_process_address_space;
use crate::process::core::{ProcessControlBlock, CURRENT_PID};
use crate::process::nonos_core::{has_saved_fpu_state, init_fpu, restore_fpu_state};
use crate::process::scheduler::preemption::{set_time_slice, DEFAULT_TIME_SLICE};
use crate::process::userspace::transitions::return_to_usermode;
use crate::smp::percpu;

pub(super) fn try_first_entry(pcb: Arc<ProcessControlBlock>, pid: u32) -> Option<Arc<ProcessControlBlock>> {
    let taken = pcb.pending_user_entry.lock().take();
    let frame = match taken {
        Some(f) => f,
        None => return Some(pcb),
    };

    let kstack = pcb.kernel_stack_top.load(Ordering::Acquire);
    if kstack == 0 {
        pcb.mark_failed();
        return None;
    }
    // Asked with the store, before anything is loaded (L77c).
    if !pcb.mark_running() {
        return None;
    }

    let cpu = percpu::current().cpu_id;
    // SAFETY: on this CPU (its own id) before it returns to the thread;
    // `kstack` is the kernel of the thread stack top, mapped while it runs.
    unsafe {
        if gdt::set_kernel_stack(cpu, kstack).is_err() {
            pcb.mark_failed();
            return None;
        }
    }
    percpu::set_kernel_stack(kstack);

    let cr3v = pcb.cr3.load(Ordering::Relaxed);
    if cr3v != 0 && switch_to_process_address_space(pid).is_err() {
        // A thread shares the inherited address space of its parent and has no
        // ASID entry of its own, so the per-pid lookup misses. Load the
        // inherited CR3 directly (single-core: no per-asid TLB scoping).
        // SAFETY: `cr3v` is the root stored in the PCB when the process
        // address space was built (kernel half mapped); the PCB is live, so
        // the space it names has not been torn down.
        unsafe { crate::memory::paging::tlb::set_cr3(crate::memory::PhysAddr::new(cr3v)) };
    }

    CURRENT_PID.store(pid, Ordering::SeqCst);
    set_time_slice(DEFAULT_TIME_SLICE);

    if has_saved_fpu_state(pid) {
        restore_fpu_state(pid);
    } else {
        init_fpu();
    }

    // The jump never returns: the block goes now, or never.
    drop(pcb);
    // SAFETY: `frame` is the first user frame of the thread, a live local; the
    // the address space of the process, kernel stack and FPU state were loaded above.
    unsafe { return_to_usermode(&frame as *const _) }
}
