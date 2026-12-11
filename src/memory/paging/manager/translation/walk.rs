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

//! `PagingManager::translate_address`: walks the live root of this CPU through
//! the directmap to the physical address, answering at 1 GiB and 2 MiB
//! blocks and naming the level where an entry is absent.

use super::super::core::PagingManager;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::layout;
use crate::memory::paging::constants::*;
use crate::memory::paging::error::{PagingError, PagingResult};
use crate::memory::paging::types::PageSize;

impl PagingManager {
    pub fn translate_address(&self, virtual_addr: VirtAddr) -> PagingResult<PhysAddr> {
        let va_val = virtual_addr.as_u64();
        let l4_idx = pml4_index(va_val);
        let l3_idx = pdpt_index(va_val);
        let l2_idx = pd_index(va_val);
        let l1_idx = pt_index(va_val);
        let offset = page_offset(va_val);
        // The CR3 of this cpu; the record of the manager is whichever cpu loaded one last.
        let cr3 = Some(crate::arch::paging::root_for(va_val) & !0xFFF).filter(|&r| r != 0);
        let cr3 = PhysAddr::new(cr3.ok_or(PagingError::NoActivePageTable)?);
        // SAFETY: the root is the one this cpu runs for va, nonzero (checked
        // above). Each table read is that root or the address in a present
        // entry that is not a block (a block at level 3 or 2 is the answer,
        // its frame never read), reached through the directmap, which maps
        // all physical memory; the tables are only read.
        unsafe {
            let l4_table =
                &*((layout::DIRECTMAP_BASE + cr3.as_u64()) as *const [u64; PAGE_TABLE_ENTRIES]);
            if !pte_is_present(l4_table[l4_idx]) {
                return Err(PagingError::Pml4NotPresent);
            }
            let l3_pa = PhysAddr::new(pte_address(l4_table[l4_idx]));
            let l3_table =
                &*((layout::DIRECTMAP_BASE + l3_pa.as_u64()) as *const [u64; PAGE_TABLE_ENTRIES]);
            if !pte_is_present(l3_table[l3_idx]) {
                return Err(PagingError::PdptNotPresent);
            }
            if pte_is_huge(l3_table[l3_idx]) {
                let page_pa = pte_address(l3_table[l3_idx]);
                let huge_offset = va_val & PageSize::Size1GiB.align_mask();
                return Ok(PhysAddr::new(page_pa + huge_offset));
            }
            let l2_pa = PhysAddr::new(pte_address(l3_table[l3_idx]));
            let l2_table =
                &*((layout::DIRECTMAP_BASE + l2_pa.as_u64()) as *const [u64; PAGE_TABLE_ENTRIES]);
            if !pte_is_present(l2_table[l2_idx]) {
                return Err(PagingError::PdNotPresent);
            }
            if pte_is_huge(l2_table[l2_idx]) {
                let page_pa = pte_address(l2_table[l2_idx]);
                let huge_offset = va_val & PageSize::Size2MiB.align_mask();
                return Ok(PhysAddr::new(page_pa + huge_offset));
            }
            let l1_pa = PhysAddr::new(pte_address(l2_table[l2_idx]));
            let l1_table =
                &*((layout::DIRECTMAP_BASE + l1_pa.as_u64()) as *const [u64; PAGE_TABLE_ENTRIES]);
            if !pte_is_present(l1_table[l1_idx]) {
                return Err(PagingError::PtNotPresent);
            }
            let page_pa = pte_address(l1_table[l1_idx]);
            Ok(PhysAddr::new(page_pa + offset as u64))
        }
    }
}
