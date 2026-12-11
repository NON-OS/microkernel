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

//! `MkThreadRedirect` (adr/0002-thread-redirect.md): what asynchronous
//! `pthread_cancel` needs to stop a thread that never calls the library.
//! The process sets one handler; marking one of its threads sends it there
//! at its next timer return to user mode, with its own id as the first
//! argument; the handler returns it to where it was with `thread_resume`, or
//! ends it. It needs the ThreadRedirect capability.

use crate::syscall::{call_raw, N_MK_THREAD_REDIRECT};

/// Set the thread handler of the process; 0 clears it. The handler never
/// returns: it calls `thread_resume` or ends the thread. It is entered as
/// if called, but no return address is written for it (the kernel writes
/// nothing to the user stack), so a return would jump nowhere defined.
pub fn thread_redirect_handler(handler: extern "C" fn(u32) -> !) -> i64 {
    redirect(0, handler as usize as u64)
}

/// Clear the thread handler of the process.
pub fn thread_redirect_clear() -> i64 {
    redirect(0, 0)
}

/// Send thread `tid` of this process to the handler at its next timer return
/// to user mode. 0, or a negative errno: ESRCH for no such thread of this
/// process, EINVAL for the caller itself or no handler set, EPERM for a
/// Linux guest, EBUSY while its last redirect is still being handled.
pub fn thread_redirect(tid: u32) -> i64 {
    redirect(1, u64::from(tid))
}

/// From the handler, return the calling thread to the registers and FPU
/// state it was redirected from. Returns only with EINVAL, when the calling
/// thread was not redirected.
pub fn thread_resume() -> i64 {
    redirect(2, 0)
}

fn redirect(op: u64, arg: u64) -> i64 {
    // SAFETY: the call takes two words by value and no pointer.
    unsafe { call_raw(N_MK_THREAD_REDIRECT, [op, arg, 0, 0, 0, 0]) }
}
