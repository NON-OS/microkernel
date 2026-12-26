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

// The NONOS x86_64 trap, for the NONOS target alone (target_os "none"): a
// host build of the same arch would hand the instruction to the host's own
// kernel, which kills a process on macOS. A host build, and every arch
// with no trap here, answers ENOSYS without it.
#[cfg(all(target_os = "none", target_arch = "x86_64"))]
#[unsafe(naked)]
pub(crate) unsafe extern "C" fn raw_syscall(
    _num: i64,
    _a1: u64,
    _a2: u64,
    _a3: u64,
    _a4: u64,
    _a5: u64,
    _a6: u64,
) -> i64 {
    core::arch::naked_asm!(
        "mov rax, rdi",
        "mov rdi, rsi",
        "mov rsi, rdx",
        "mov rdx, rcx",
        "mov r10, r8",
        "mov r8, r9",
        "mov r9, [rsp + 8]",
        "syscall",
        "ret",
    );
}

#[cfg(not(all(target_os = "none", target_arch = "x86_64")))]
pub(crate) unsafe extern "C" fn raw_syscall(
    _num: i64,
    _a1: u64,
    _a2: u64,
    _a3: u64,
    _a4: u64,
    _a5: u64,
    _a6: u64,
) -> i64 {
    -38
}
