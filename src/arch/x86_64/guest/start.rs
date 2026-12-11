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

//! The first registers of a guest program, the check on a context about to be
//! entered, and the way back to user mode on it.

use crate::arch::context::SavedUser;
use crate::process::userspace::{restore_user_context_iretq, USER_CS, USER_DS, USER_RFLAGS};

const USER_VA_MAX: u64 = 0x0000_7FFF_FFFF_FFFF;

/// Everything zero but the entry point, the stack and the constants the ABI
/// fixes.
pub fn fresh(entry: u64, sp: u64) -> SavedUser {
    SavedUser {
        rax: 0,
        rbx: 0,
        rcx: 0,
        rdx: 0,
        rsi: 0,
        rdi: 0,
        rbp: 0,
        r8: 0,
        r9: 0,
        r10: 0,
        r11: 0,
        r12: 0,
        r13: 0,
        r14: 0,
        r15: 0,
        rip: entry,
        rsp: sp,
        rflags: USER_RFLAGS,
        cs: USER_CS as u64,
        ss: USER_DS as u64,
        // The thread pointer belongs to the runtime that is being replaced.
        fs_base: 0,
        gs_base: 0,
    }
}

/// True for a context that returns to user mode: the user selectors, and
/// rip and a non-null rsp in the low half.
pub fn sane(c: &SavedUser) -> bool {
    c.cs == USER_CS as u64
        && c.ss == USER_DS as u64
        && c.rip <= USER_VA_MAX
        && c.rsp <= USER_VA_MAX
        && c.rsp != 0
}

/// Return to user mode on `ctx`, with `tls`, the thread pointer the
/// thread control block holds, installed.
///
/// The scheduler installs the base of the control block on every switch, and
/// this path deliberately does not go through the scheduler, so the
/// register is written here as well.
///
/// # Safety
///
/// `ctx` passed `sane` or came through `from_words`, and the address space
/// on cr3 is the calling thread.
pub unsafe fn resume(mut ctx: SavedUser, tls: u64) -> ! {
    ctx.fs_base = tls;
    crate::arch::context::set_user_tls(tls);
    /*
     * SAFETY: `ctx` is a local, so it outlives the five pushes the restore
     * makes below rsp. The contract of the caller gives the user selectors,
     * rip and rsp in the low half, and the address space of this thread.
     */
    unsafe { restore_user_context_iretq(&ctx) }
}
