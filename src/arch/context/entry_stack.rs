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

//! The stack pointer a process first enters user mode with, for each
//! instruction set, as a pure rule the host proofs mount. Not where the
//! stack is mapped (process_spawn::user_stack) nor how it is entered.

/// The instruction sets the kernel builds for, as the entry rule tells them
/// apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Isa {
    X86_64,
    Aarch64,
    Riscv64,
}

/// The instruction set of this build.
pub(crate) const BUILT: Isa = if cfg!(target_arch = "x86_64") {
    Isa::X86_64
} else if cfg!(target_arch = "aarch64") {
    Isa::Aarch64
} else {
    Isa::Riscv64
};

/// The entry stack pointer on `isa` for a stack whose exclusive top is
/// `top`, a 16-byte boundary. x86_64 enters as a called function does, 8
/// bytes below the boundary (System V AMD64 ABI, 3.2.2). aarch64 and
/// riscv64 keep SP 16-byte aligned at every instruction (AAPCS64 6.4.5.1,
/// RISC-V psABI, the integer calling convention), and their compilers fold
/// that into address arithmetic: they enter at `top` itself.
pub(crate) const fn entry_sp_for(isa: Isa, top: u64) -> u64 {
    match isa {
        Isa::X86_64 => top.saturating_sub(8),
        Isa::Aarch64 | Isa::Riscv64 => top,
    }
}

/// The entry stack pointer of this build for a stack whose exclusive top is
/// `top`, a 16-byte boundary.
pub(crate) const fn entry_stack_pointer(top: u64) -> u64 {
    entry_sp_for(BUILT, top)
}

/// Whether `sp` is a stack pointer `isa` can enter user mode with. aarch64
/// and riscv64 need a 16-byte boundary: entered off one, compiled code forms
/// addresses from SP that miss their fields by 8 bytes. x86_64 takes any, as
/// a capsule enters 8 below the boundary and a Linux guest on it.
pub(crate) const fn entry_sp_valid_for(isa: Isa, sp: u64) -> bool {
    match isa {
        Isa::X86_64 => true,
        Isa::Aarch64 | Isa::Riscv64 => sp.is_multiple_of(16),
    }
}

/// Whether this build can enter user mode with the stack pointer `sp`.
pub(crate) const fn entry_sp_valid(sp: u64) -> bool {
    entry_sp_valid_for(BUILT, sp)
}
