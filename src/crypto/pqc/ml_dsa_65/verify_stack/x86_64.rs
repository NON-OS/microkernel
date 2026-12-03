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

use super::dedicated::{trampoline, VerifyCall};

pub(super) unsafe fn call_on_stack(call: &VerifyCall, stack_top: usize) -> i32 {
    let rc: i64;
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
