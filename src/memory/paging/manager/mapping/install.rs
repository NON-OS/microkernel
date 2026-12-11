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

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use super::super::tlb_scope::mutation_asid;
use super::tables::{alloc_table, table_at};
use crate::arch::paging::descriptor;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::*;
use crate::memory::paging::error::{PagingError, PagingResult};

// CR3 holds the PML4 physical address in bits [51:12]; the low 12 bits are
// flags / PCID. Masking them off yields the active page-table frame.
const CR3_FRAME_MASK: u64 = !0xFFF;

impl PagingManager {
    /// Write the leaf for `va`. A `fresh` leaf is refused, AlreadyMapped and
    /// with nothing written, when one is present: two threads backing the
    /// same fixed range each found it empty, and the leaf of the second replaced
    /// the first and orphaned its frame for good (NKA-2026-069).
    pub(in crate::memory::paging::manager) fn install_mapping(
        &self,
        va: VirtAddr,
        pa: PhysAddr,
        flags: u64,
        fresh: bool,
    ) -> PagingResult<PendingFlush> {
        let va_val = va.as_u64();
        let (l4_idx, l3_idx, l2_idx, l1_idx) =
            (pml4_index(va_val), pdpt_index(va_val), pd_index(va_val), pt_index(va_val));
        // The live per-cpu cr3, not the cached field of the manager.
        let cr3 = PhysAddr::new(crate::arch::paging::root_for(va_val) & CR3_FRAME_MASK);
        // SAFETY: eKisNonos <ekisanon@proton.me> - cr3 is the running root, and page
        // tables are reached through the directmap.
        let replaced = unsafe {
            let l4 = &mut *table_at(cr3);
            if !pte_is_present(l4[l4_idx]) {
                alloc_table(&mut l4[l4_idx])?;
            }
            let l3 = &mut *table_at(PhysAddr::new(pte_address(l4[l4_idx])));
            if !pte_is_present(l3[l3_idx]) {
                alloc_table(&mut l3[l3_idx])?;
            }
            let l2 = &mut *table_at(PhysAddr::new(pte_address(l3[l3_idx])));
            if !pte_is_present(l2[l2_idx]) {
                alloc_table(&mut l2[l2_idx])?;
            }
            let l1 = &mut *table_at(PhysAddr::new(pte_address(l2[l2_idx])));
            let old = l1[l1_idx];
            if fresh && pte_is_present(old) {
                return Err(PagingError::AlreadyMapped);
            }
            l1[l1_idx] = descriptor::leaf(pa.as_u64(), flags);
            pte_is_present(old)
        };
        /*
         * Paid by the caller once the manager lock is released; nothing
         * remote is owed when the entry was absent (`after_install`).
         */
        let asid = mutation_asid(va, Some(crate::smp::percpu::active_asid()));
        Ok(PendingFlush::after_install(va, asid, replaced))
    }
}
