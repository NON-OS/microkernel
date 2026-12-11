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

//! The two returns to user mode a scheduler resumes a thread by: sysret
//! with a result in rax, and iretq from a whole captured user context.

use super::types::UserContext;

#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn sysret_to_usermode(rip: u64, rsp: u64, rflags: u64, retval: u64) -> ! {
    core::arch::naked_asm!(
        "mov rax, rdi",
        "shr rax, 47",
        "cmp rax, 0",
        "je 2f",
        "cmp rax, 0x1FFFF",
        "jne 1f",
        "2:",
        "mov rax, rcx",
        "mov rcx, rdi",
        "mov r11, rdx",
        "mov rsp, rsi",
        "xor rbx, rbx",
        "xor rdx, rdx",
        "xor rsi, rsi",
        "xor rdi, rdi",
        "xor rbp, rbp",
        "xor r8, r8",
        "xor r9, r9",
        "xor r10, r10",
        "xor r12, r12",
        "xor r13, r13",
        "xor r14, r14",
        "xor r15, r15",
        "swapgs",
        "sysretq",
        "1:",
        "ud2",
    );
}

// Restore a captured CPL=3 user context and iretq into user mode.
//
// `ctx` points at a `UserContext` whose first 160 bytes are laid out
// to match the pushed frame of the trap-entry trampoline:
//
//     0..=112, eight bytes each: r15 r14 r13 r12 r11 r10 r9 r8
//                                rdi rsi rbp rbx rdx rcx rax
//     120 rip, 128 cs, 136 rflags, 144 rsp, 152 ss
//
// fs_base / gs_base at offsets 160 / 168 are present in `UserContext`
// but not used by this restore path.
//
// The function builds the CPU iretq 5-tuple on the current kernel
// stack from the saved frame, restores the GPRs, performs `swapgs`
// when returning to CPL=3, and `iretq`s. Caller invariants:
//   - TSS.RSP0 must already be the next user-mode trap stack
//     (`gdt::set_kernel_stack(cpu, kernel_stack_top)` is the producer
//     and is called by the scheduler before this function).
//   - CR3 must already be the address space of the target capsule.
//   - Caller is responsible for FPU restore.
#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn restore_user_context_iretq(ctx: *const UserContext) -> ! {
    core::arch::naked_asm!(
        // Build iretq 5-tuple on the current kernel stack: ss, rsp, rflags, cs, rip
        // (pushed in reverse so the last push is rip, which the CPU pops first).
        "push qword ptr [rdi + 152]", // ss
        "push qword ptr [rdi + 144]", // user rsp
        "push qword ptr [rdi + 136]", // rflags
        "push qword ptr [rdi + 128]", // cs
        "push qword ptr [rdi + 120]", // rip
        // Restore GPRs. rdi must be restored last because we are still
        // using it as the context pointer.
        "mov r15, [rdi + 0]",
        "mov r14, [rdi + 8]",
        "mov r13, [rdi + 16]",
        "mov r12, [rdi + 24]",
        "mov r11, [rdi + 32]",
        "mov r10, [rdi + 40]",
        "mov r9,  [rdi + 48]",
        "mov r8,  [rdi + 56]",
        "mov rsi, [rdi + 72]",
        "mov rbp, [rdi + 80]",
        "mov rbx, [rdi + 88]",
        "mov rdx, [rdi + 96]",
        "mov rcx, [rdi + 104]",
        "mov rax, [rdi + 112]",
        "mov rdi, [rdi + 64]", // restore rdi LAST
        // Returning to CPL=3 means the CS we just pushed has RPL bits
        // set. Inspect the saved CS at [rsp+8] (rip is at [rsp+0]).
        "test byte ptr [rsp + 8], 3",
        "jz 1f",
        "swapgs",
        crate::security::hardening::spectre_mitigations::verw_to_user!(),
        "1:",
        "iretq",
    );
}
