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

use crate::arch::x86_64::asm::SYSCALL_FRAME_WORDS;
use crate::process::context::Context;
use crate::process::signal::delivery::run_on_syscall_return;

/// The frame syscall.S saved at entry, as the hook sees it: the syscall's
/// return value in the slot the saved rax held, then every user register the
/// entry pushed, in push order reversed. The callee-saved five are here
/// because the entry saved them before any Rust ran; read live in the hook
/// they held whatever its own prologue and callers had put there
/// (NKA-2026-031).
#[repr(C)]
pub struct SyscallSavedFrame {
    pub rax: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub rcx: u64,
    pub r11: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rdx: u64,
    pub pad: [u64; 2],
    pub rbx: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
}

const _: () = assert!(core::mem::size_of::<SyscallSavedFrame>() == SYSCALL_FRAME_WORDS * 8);

#[no_mangle]
pub extern "C" fn syscall_return_signal_hook(frame: *const SyscallSavedFrame) {
    // SAFETY: ek@nonos.systems: after syscall_handler returns, the entry
    // shim drops the stack-passed sixth argument, the frame pointer, the pad
    // and the saved syscall number, then pushes the return value into that
    // last slot, so `frame` is the base of the SYSCALL_FRAME_WORDS words the
    // entry saved (syscall.S), laid out as `SyscallSavedFrame`, which the
    // assertion above holds to that count.
    let frame = unsafe { &*frame };
    run_on_syscall_return(|| capture_user_context(frame));
}

fn capture_user_context(frame: &SyscallSavedFrame) -> Context {
    Context {
        rax: frame.rax,
        rbx: frame.rbx,
        rcx: frame.rcx,
        rdx: frame.rdx,
        rsi: frame.rsi,
        rdi: frame.rdi,
        rbp: frame.rbp,
        rsp: read_user_rsp(),
        r8: frame.r8,
        r9: frame.r9,
        r10: frame.r10,
        r11: frame.r11,
        r12: frame.r12,
        r13: frame.r13,
        r14: frame.r14,
        r15: frame.r15,
        rip: frame.rcx,
        rflags: frame.r11,
    }
}

#[inline]
fn read_user_rsp() -> u64 {
    let rsp: u64;
    // SAFETY: ek@nonos.systems: gs:0x28 is the per-CPU slot the entry
    // shim wrote the user RSP to before switching stacks. Kernel GS is
    // active across this hook, so the read targets the right base.
    unsafe {
        core::arch::asm!(
            "mov {0}, gs:0x28",
            out(reg) rsp,
            options(nomem, nostack, preserves_flags),
        );
    }
    rsp
}
