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

//! x86_64 user mode transitions: re-exports the assembly entry and return
//! paths, and `exec_process`, which loads a context CR3 and enters user
//! mode at its entry and stack.

pub use super::asm::{jump_to_usermode, return_to_usermode};
pub use super::ret_paths::{restore_user_context_iretq, sysret_to_usermode};
use super::types::ExecContext;

// CR4 belongs to `memory::mmu`, which brings SMEP, SMAP and UMIP up once at
// boot and reports what the hardware confirmed. This file used to carry its
// own copy of that write; it is gone rather than delegated, because a second
// place that can turn a protection on is a second place that can be reached
// with a different idea of what is already on.

/// Loads `ctx.cr3` and enters user mode at `ctx.entry` on `ctx.stack`.
///
/// # Safety
/// `ctx.cr3` is a live root that maps the running kernel and this
/// process image and stack, and `ctx.entry`/`ctx.stack` are user addresses
/// in it; this CPU TSS and GS hold the kernel stack of the thread.
pub unsafe fn exec_process(ctx: &ExecContext) -> ! {
    x86_64::instructions::interrupts::disable();
    // SAFETY: the contract of this fn: the root maps the kernel, so the code
    // after the load still runs.
    unsafe {
        core::arch::asm!("mov cr3, {}", in(reg) ctx.cr3, options(nostack));
    }
    crate::security::speculation::kernel_exit();
    // SAFETY: the contract of this fn: user entry and stack in the loaded space.
    unsafe {
        jump_to_usermode(ctx.entry, ctx.stack, ctx.argc);
    }
}
