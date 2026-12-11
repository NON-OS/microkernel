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

//! The stack pointer in assembly: reading SP, and continuing in a function
//! on a new stack with the frame pointer and link register cleared.

use core::arch::asm;

/// Continue in `f(arg)` on the stack whose top is `top`, leaving the current
/// stack and every frame on it behind.
///
/// # Safety
/// `top` the 16-byte aligned top of a mapped stack nothing else runs on, and
/// `arg` valid for `f` without anything on the stack being left.
pub(super) unsafe fn run_on(top: u64, arg: *const (), f: extern "C" fn(*const ()) -> !) -> ! {
    // x16: an indirect branch through it lands on the `bti c` a function
    // starts with. x29 and x30 zeroed, so a backtrace ends at `f`.
    asm!(
        "mov sp, {top}",
        "mov x29, xzr",
        "mov x30, xzr",
        "br x16",
        top = in(reg) top,
        in("x0") arg,
        in("x16") f,
        options(noreturn),
    )
}

pub(super) fn current_stack_pointer() -> u64 {
    let sp: u64;
    // SAFETY: copies SP into a register; nothing is written.
    unsafe {
        asm!("mov {}, sp", out(reg) sp, options(nostack));
    }
    sp
}
