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

//! The first entry of a process to EL0 on a switch: takes its pending `UserEntry`,
//! loads its address space, FP state, thread register and PAC key, then
//! enters user mode. Marks the PCB failed where the entry cannot happen.

use alloc::sync::Arc;
use core::sync::atomic::Ordering;

use crate::arch::aarch64::context::enter::enter_user;
use crate::arch::aarch64::fpu;
use crate::process::core::{ProcessControlBlock, CURRENT_PID};
use crate::process::scheduler::preemption::{set_time_slice, DEFAULT_TIME_SLICE};

use super::address_space::swap_address_space;

pub(super) fn try_first_entry(
    pcb: Arc<ProcessControlBlock>,
    pid: u32,
) -> Option<Arc<ProcessControlBlock>> {
    let taken = pcb.pending_user_entry.lock().take();
    let mut entry = match taken {
        Some(e) => e,
        None => return Some(pcb),
    };

    let kstack = pcb.kernel_stack_top.load(Ordering::Acquire);
    if kstack == 0 {
        pcb.mark_failed();
        return None;
    }

    if entry.kernel_sp == 0 {
        entry.kernel_sp = kstack;
    } else if entry.kernel_sp != kstack {
        pcb.mark_failed();
        return None;
    }

    // Asked with the store, before anything is loaded (L77c).
    if !pcb.mark_running() {
        return None;
    }
    if swap_address_space(&pcb).is_err() {
        pcb.mark_failed();
        return None;
    }

    CURRENT_PID.store(pid, Ordering::SeqCst);
    set_time_slice(DEFAULT_TIME_SLICE);

    fpu::prepare_incoming();
    // Its own thread register, not the last task (context::tls).
    crate::arch::aarch64::context::write_user_tls(pcb.get_tls_base());
    // The IA key it enters EL0 with, its own (security::pac).
    crate::arch::aarch64::security::enter_process(
        pcb.tgid.load(Ordering::Relaxed),
        pcb.cr3.load(Ordering::Relaxed),
    );

    // The entry never returns: the block goes now, or never (NKA-2026-079).
    drop(pcb);
    // SAFETY: swap_address_space loaded the space of this process above, and the
    // the kernel stack of the entry is this thread.
    if unsafe { enter_user(&entry) }.is_err() {
        mark_failed(pid);
    }
    None
}

/// The block of `pid`, found again, marked failed: an entry that did not
/// happen after the reference of its caller was dropped, with the tables of
/// the process loaded on this CPU, so its group is not torn down under it.
pub(super) fn mark_failed(pid: u32) {
    if let Some(pcb) = crate::process::core::PROCESS_TABLE.find_by_pid(pid) {
        pcb.mark_failed_on_tables();
    }
}
