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

//! `call_on_stack` for x86_64: moves RSP to the 16-byte aligned verify
//! stack, keeps the old RSP in its top slot, calls the trampoline and
//! restores RSP.

use super::dedicated::{trampoline, VerifyCall};

/// Runs the trampoline on the stack ending at `stack_top`.
///
/// # Safety
/// `stack_top` is the top of a stack nothing else uses during the call,
/// deep enough for the verify of PQClean, and `call` is valid for trampoline.
pub(super) unsafe fn call_on_stack(call: &VerifyCall, stack_top: usize) -> i32 {
    let rc: i64;
    // SAFETY: the contract of this fn. The old RSP is kept in the new stack
    // top slot and restored after the call; the clobbers of the C ABI are
    // declared, and RSP is 16-aligned at the call as the ABI wants.
    unsafe {
        core::arch::asm!(
            "mov r11, rsp",
            "mov rsp, {stack_top}",
            "and rsp, -16",
            "sub rsp, 16",
            "mov [rsp], r11",
            "call {entry}",
            "mov rsp, [rsp]",
            stack_top = in(reg) stack_top,
            entry = in(reg) trampoline,
            in("rdi") call as *const VerifyCall,
            lateout("rax") rc,
            lateout("r11") _,
            clobber_abi("C"),
        );
    }
    rc as i32
}
