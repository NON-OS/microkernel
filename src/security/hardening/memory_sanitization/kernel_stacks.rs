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

//! Wiping the per-process kernel stacks at shutdown. They come from the page
//! allocator, not the heap, and sit in the kernel half, so neither the heap
//! erase nor the process wipe reaches them; they hold user bytes a syscall
//! copied in. The running stack is skipped by address, not pid, since the wipe
//! runs on whichever stack the caller entered on.

use super::zero::secure_zero;
use crate::memory::addr::VirtAddr;
use crate::memory::layout;
use crate::memory::paging::manager;
use crate::process::userspace::constants::KERNEL_STACK_SIZE;
use core::sync::atomic::Ordering;

/// Zero every process kernel stack except the one in use; false when the
/// process table was held. For the last CPU running, once the user spaces are
/// scrubbed: that took the paging lock from whoever halted holding it.
pub(super) fn wipe_kernel_stacks() -> bool {
    let here = crate::arch::stack_pointer();
    crate::process::get_process_table().each_to_stop(|pcb| {
        let top = pcb.kernel_stack_top.load(Ordering::Acquire);
        let Some(base) = top.checked_sub(KERNEL_STACK_SIZE as u64) else {
            return;
        };
        // The live stack. Erasing it would take the return addresses this call
        // still needs with it.
        if here >= base && here < top {
            return;
        }
        wipe_stack(base, top);
    })
}

fn wipe_stack(base: u64, top: u64) {
    let page = layout::PAGE_SIZE as u64;
    let mut va = base;
    while va < top {
        // Kernel stack pages are mapped in the kernel half, which every
        // address space shares, so translating in the current one finds
        // them. Going through the directmap keeps this identical to the
        // user-range wipe and skips anything already unmapped.
        if let Some(pa) = manager::translate_address(VirtAddr::new(va)) {
            let direct = layout::DIRECTMAP_BASE.wrapping_add(pa.as_u64());
            // SAFETY: the translation says this frame is mapped, and the
            // directmap covers physical memory read-write for the kernel.
            // The stack is not the running one and the other CPUs are
            // stopped, so nothing is executing on it.
            unsafe { secure_zero(direct as *mut u8, page as usize) };
        }
        va = match va.checked_add(page) {
            Some(next) => next,
            None => break,
        };
    }
}
