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

//! The stack top of each CPU, in the stack window or the bank of the image, moving the
//! boot CPU onto its window stack, and the space left on the current stack.

use super::{register, state};
use crate::arch::aarch64::mmu;

/// The top of CPU `cpu_id` stack: in the stack window, where the 32 KiB
/// above the slot is never mapped, once the window exists, and on the
/// bank in the image before.
pub fn get_kernel_stack(cpu_id: usize) -> Option<u64> {
    mmu::cpu_stack_top(cpu_id).or_else(|| state::kernel_top(cpu_id))
}

/// Move the boot CPU onto its own stack in the stack window and continue in
/// `f(arg)` there. Stays where it is, and calls `f` from here, when the window
/// has no stack for it.
///
/// # Safety
/// On the boot CPU, once; `arg` is what `f` expects and stays valid with no
/// frame of the caller holding it, since every frame here is left behind.
pub unsafe fn boot_cpu_onto_window(arg: *const (), f: extern "C" fn(*const ()) -> !) -> ! {
    let Some(top) = mmu::cpu_stack_top(0) else {
        crate::sys::serial::println(
            b"[STACK] no stack window: the boot CPU keeps its unguarded stack",
        );
        f(arg)
    };
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[STACK] window ").hex(mmu::STACK_WINDOW).str(b": ").dec(mmu::CPU_SLOTS as u64);
    l.str(b" CPU stacks of ").dec(mmu::STACK_SIZE / 1024).str(b" KiB, ");
    l.dec((mmu::STACK_SLOT - mmu::STACK_SIZE) / 1024)
        .str(b" KiB unmapped above each; boot CPU to ");
    l.hex(top).end();
    // SAFETY: slot 0 belongs to the boot CPU, mapped by the window and run on
    // by nothing else; `arg` outlives these frames (the contract of this function).
    unsafe { register::run_on(top, arg, f) }
}

/// Continue in `f(arg)` on the stack whose top is `top`, leaving the
/// current stack and every frame on it behind.
///
/// # Safety
/// As `register::run_on`: `top` the top of a mapped stack nothing else runs
/// on, `arg` valid for `f` without the current stack.
pub(crate) unsafe fn run_on(top: u64, arg: *const (), f: extern "C" fn(*const ()) -> !) -> ! {
    register::run_on(top, arg, f)
}

pub fn current_stack_pointer() -> u64 {
    register::current_stack_pointer()
}

pub fn stack_remaining() -> Option<usize> {
    let sp = current_stack_pointer();
    let cpu = super::super::super::cpu::cpu_id();
    let base = get_kernel_stack(cpu)? - mmu::STACK_SIZE;
    Some(sp.saturating_sub(base) as usize)
}
