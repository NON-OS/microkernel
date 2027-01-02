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

//! How far one TLB invalidation goes. On aarch64 `invalidate_page` and
//! `invalidate_all` are carried out on every CPU and waited for; on x86_64
//! and riscv64 they reach the CPU that runs them.

/// Whether every CPU has dropped the translation when `invalidate_page` or
/// `invalidate_all` returns.
#[inline(always)]
pub const fn invalidation_reaches_every_cpu() -> bool {
    cfg!(target_arch = "aarch64")
}

/// Forget what this CPU fetched before: an invalidation by another CPU ends
/// the accesses of this one, not the instructions it has already fetched.
#[inline]
pub fn synchronize_fetches() {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: ISB refetches the instructions after it and changes nothing else.
    unsafe {
        core::arch::asm!("isb", options(nostack, preserves_flags));
    }
}

/// Drop the translation of one page on this CPU, and on no other.
#[inline]
pub fn invalidate_page_here(va: u64) {
    #[cfg(target_arch = "aarch64")]
    crate::arch::aarch64::mmu::flush_tlb_page_here(va);
    #[cfg(not(target_arch = "aarch64"))]
    super::tlb::invalidate_page(va);
}
