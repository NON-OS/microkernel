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

//! Finding the entry that governs an address in the running space.

use super::super::super::core::PagingManager;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::layout;
use crate::memory::paging::constants::*;
use crate::memory::paging::error::{PagingError, PagingResult};

/// The leaf entry for an address, and the size bit its level requires.
pub(super) type Leaf = (*mut u64, u64);

fn table(pa: u64) -> *mut [u64; PAGE_TABLE_ENTRIES] {
    (layout::DIRECTMAP_BASE + pa) as *mut [u64; PAGE_TABLE_ENTRIES]
}

impl PagingManager {
    pub(super) fn leaf_for(&self, va: VirtAddr) -> PagingResult<Leaf> {
        let v = va.as_u64();
        // The running root, not a manager-wide field (address_space/switch.rs).
        self.active_page_table.ok_or(PagingError::NoActivePageTable)?;
        let cr3 = PhysAddr::new(crate::arch::paging::root_for(v) & !0xFFF);
        /*
         * SAFETY: cr3 is the root this cpu runs for v, and &self is held
         * under the manager lock. Each table reached is that root or the
         * address in a present entry that is not a block, through the
         * directmap, which maps all physical memory; a block at level 3 or
         * 2 is returned as the leaf, its frame never read as a table. Only
         * pointers are formed here (addr_of_mut!), no references.
         */
        unsafe {
            let e4 = core::ptr::addr_of_mut!((*table(cr3.as_u64()))[pml4_index(v)]);
            if !pte_is_present(*e4) {
                return Err(PagingError::Pml4NotPresent);
            }
            let e3 = core::ptr::addr_of_mut!((*table(pte_address(*e4)))[pdpt_index(v)]);
            if !pte_is_present(*e3) {
                return Err(PagingError::PdptNotPresent);
            }
            if pte_is_huge(*e3) {
                return Ok((e3, PTE_HUGE_PAGE));
            }
            let e2 = core::ptr::addr_of_mut!((*table(pte_address(*e3)))[pd_index(v)]);
            if !pte_is_present(*e2) {
                return Err(PagingError::PdNotPresent);
            }
            if pte_is_huge(*e2) {
                return Ok((e2, PTE_HUGE_PAGE));
            }
            let e1 = core::ptr::addr_of_mut!((*table(pte_address(*e2)))[pt_index(v)]);
            if !pte_is_present(*e1) {
                return Err(PagingError::PtNotPresent);
            }
            Ok((e1, 0))
        }
    }
}
