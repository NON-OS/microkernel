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

//! Clearing a leaf in the address space this cpu is running.

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use super::super::tlb_scope::mutation_asid;
use super::tables::{direct, last_at};
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::*;
use crate::memory::paging::entry_store::store;
use crate::memory::paging::error::{PagingError, PagingResult};

impl PagingManager {
    pub(in crate::memory::paging::manager) fn remove_mapping(
        &self,
        va: VirtAddr,
    ) -> PagingResult<(PhysAddr, PendingFlush)> {
        let va_val = va.as_u64();
        // The live per-cpu root, not the manager cached one.
        let cr3 = PhysAddr::new(crate::arch::paging::root_for(va_val) & !0xFFF);
        /*
         * SAFETY: cr3 is the root this cpu runs for va, and this walker runs
         * under the manager lock its caller holds, so the tables it reaches
         * change under no one else; the leaf cleared is in the last-level
         * table `last_at` reached, and a block on the way is refused before
         * anything is read as a table.
         */
        let pa = unsafe {
            let l1 =
                &mut *last_at(&mut direct(), cr3, va_val, false, PagingError::InvalidPageSize)?;
            let l1_idx = pt_index(va_val);
            if !pte_is_present(l1[l1_idx]) {
                return Err(PagingError::PtNotPresent);
            }
            let pa = PhysAddr::new(pte_address(l1[l1_idx]));
            store(&mut l1[l1_idx], 0);
            pa
        };
        /*
         * Scoped to the asid that owned the mapping, so the ipi reaches the
         * cores running it and no others.
         */
        let asid = mutation_asid(va, Some(crate::smp::percpu::active_asid()));
        Ok((pa, PendingFlush::after_remove(va, asid)))
    }
}
