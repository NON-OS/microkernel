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

//! riscv64 TLB flushes by `sfence.vma`: all entries, one page or one ASID.

use core::arch::asm;

pub fn flush_tlb_all() {
    // SAFETY: SFENCE.VMA only drops cached translations, so the next access
    // walks the tables again; it writes no memory.
    unsafe {
        asm!("sfence.vma", options(nostack));
    }
}

pub fn flush_tlb_page(addr: usize) {
    // SAFETY: as flush_tlb_all, for the page at `addr`; any value is legal.
    unsafe {
        asm!("sfence.vma {}, zero", in(reg) addr, options(nostack));
    }
}

pub fn flush_tlb_asid(asid: usize) {
    // SAFETY: as flush_tlb_all, for one address space; any value is legal.
    unsafe {
        asm!("sfence.vma zero, {}", in(reg) asid, options(nostack));
    }
}
