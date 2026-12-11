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

//! TLB and CR3 operations: page and full flushes counted in
//! `PAGING_STATS`, and `get_current_cr3` and `set_cr3` over the arch layer.

use super::globals::PAGING_STATS;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::error::PagingResult;
use crate::memory::paging::tlb;

pub fn flush_tlb(virtual_addr: Option<VirtAddr>) -> PagingResult<()> {
    PAGING_STATS.record_tlb_flush();
    match virtual_addr {
        Some(addr) => tlb::invalidate_page(addr),
        None => tlb::invalidate_all(),
    }
    Ok(())
}

pub fn invalidate_page(va: VirtAddr) {
    tlb::invalidate_page(va);
    PAGING_STATS.record_tlb_flush();
}

pub fn invalidate_all_pages() {
    tlb::invalidate_all();
    PAGING_STATS.record_tlb_flush();
}

pub fn get_current_cr3() -> PhysAddr {
    tlb::get_cr3()
}

/// # Safety
/// As tlb::set_cr3: `page_table_pa` is a live root mapping the kernel.
pub unsafe fn set_cr3(page_table_pa: PhysAddr) {
    // SAFETY: the root contract is this fn, passed on.
    unsafe { tlb::set_cr3(page_table_pa) }
}

pub fn enable_write_protection() {
    tlb::enable_write_protection();
}

/// Let ring 0 write through read-only mappings until enabled again.
///
/// # Safety
/// The caller writes only what it means to through read-only mappings while
/// protection is off, and turns it back on before anything else runs here.
pub unsafe fn disable_write_protection() {
    // SAFETY: the contract of this function is that of tlb::disable_write_protection.
    unsafe {
        tlb::disable_write_protection();
    }
}
