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

//! Returning a guest to EL0 on a context the kernel built or the supervisor
//! wrote.

use core::sync::atomic::Ordering;

use super::SavedUser;
use crate::arch::aarch64::context::{resume_user, write_user_tls};
use crate::process::signal::SIGSEGV;

/// Return to EL0 on `ctx`, with `tls`, the thread pointer the control
/// block holds, in tpidr_el0, and the kernel stack of the thread for the
/// next exception. A thread with no kernel stack cannot take one, so it
/// ends on SIGSEGV instead of entering EL0.
///
/// # Safety
///
/// `ctx` passed `sane` or came through `from_words`, and the address space
/// installed is the calling thread.
pub unsafe fn resume(mut ctx: SavedUser, tls: u64) -> ! {
    let kstack = crate::process::current_pid()
        .and_then(|pid| {
            crate::process::with_process(pid, |p| p.kernel_stack_top.load(Ordering::Acquire))
        })
        .unwrap_or(0);
    ctx.kernel_sp = kstack;
    write_user_tls(tls);
    /*
     * SAFETY: the contract of the caller gives EL0t, pc and sp in the low half
     * and the address space of this thread; `kernel_sp` is its own kernel
     * stack, which `resume_user` refuses when zero.
     */
    let _ = unsafe { resume_user(&ctx) };
    crate::process::terminate_current_with_signal(SIGSEGV)
}
