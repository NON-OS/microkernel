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

//! Resolving an address in an address space that is not running.

use super::tables::table_at;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::*;

use super::super::core::PagingManager;

impl PagingManager {
    pub(in crate::memory::paging::manager) fn translate_in_asid(
        &self,
        asid: u32,
        va: VirtAddr,
    ) -> Option<PhysAddr> {
        let v = va.as_u64();
        let own = self.address_spaces.get(&asid)?.cr3_value.as_u64();
        let cr3 = PhysAddr::new(crate::arch::paging::root_in(own, v));
        /*
         * SAFETY: cr3 is the root of `asid`, an address space this
         * manager keeps (the lookup above found it), and &self is held
         * under the manager lock. Each table read is the root or the
         * address in a present entry that is not a block (a block at level
         * 3 or 2 is the answer, its frame never read), reached through the
         * directmap, which maps all physical memory; nothing is written.
         */
        unsafe {
            let e4 = (*table_at(cr3))[pml4_index(v)];
            if !pte_is_present(e4) {
                return None;
            }
            let e3 = (*table_at(PhysAddr::new(pte_address(e4))))[pdpt_index(v)];
            if !pte_is_present(e3) {
                return None;
            }
            if pte_is_huge(e3) {
                return Some(PhysAddr::new(pte_address(e3) + (v & 0x3fff_ffff)));
            }
            let e2 = (*table_at(PhysAddr::new(pte_address(e3))))[pd_index(v)];
            if !pte_is_present(e2) {
                return None;
            }
            if pte_is_huge(e2) {
                return Some(PhysAddr::new(pte_address(e2) + (v & 0x1f_ffff)));
            }
            let e1 = (*table_at(PhysAddr::new(pte_address(e2))))[pt_index(v)];
            if !pte_is_present(e1) {
                return None;
            }
            Some(PhysAddr::new(pte_address(e1) + (v & 0xfff)))
        }
    }
}
