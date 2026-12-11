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

//! riscv64 fences: `fence`, `fence.i` and `sfence.vma` variants for all,
//! one address, one ASID or both.

use core::arch::asm;

/*
 * Every fence here only orders or flushes: it reads and writes no memory
 * and no register the compiler allocates, and it cannot fault in S-mode.
 * No memory option is claimed, so the compiler also keeps its own loads
 * and stores on the side of the fence the source put them.
 */

pub fn fence() {
    // SAFETY: FENCE orders memory accesses and has no other effect.
    unsafe { asm!("fence", options(nostack)) }
}

pub fn fence_i() {
    // SAFETY: FENCE.I makes earlier stores visible to this hart
    // instruction fetch and has no other effect.
    unsafe { asm!("fence.i", options(nostack)) }
}

pub fn sfence_vma() {
    // SAFETY: SFENCE.VMA drops cached translations; the hart walks the
    // page tables again, which only makes stale entries go away.
    unsafe { asm!("sfence.vma", options(nostack)) }
}

pub fn sfence_vma_addr(addr: usize) {
    // SAFETY: as in sfence_vma, for the one page at `addr`; any value is a
    // legal operand.
    unsafe { asm!("sfence.vma {}, zero", in(reg) addr, options(nostack)) }
}

pub fn sfence_vma_asid(asid: usize) {
    // SAFETY: as in sfence_vma, for one address space; any value is a
    // legal operand.
    unsafe { asm!("sfence.vma zero, {}", in(reg) asid, options(nostack)) }
}

pub fn sfence_vma_addr_asid(addr: usize, asid: usize) {
    // SAFETY: as in sfence_vma, for one page of one address space; any
    // values are legal operands.
    unsafe { asm!("sfence.vma {}, {}", in(reg) addr, in(reg) asid, options(nostack)) }
}
