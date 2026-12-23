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

//! Rewriting the flags of a mapping in the running address space.

use super::super::super::core::PagingManager;
use super::super::super::pending_flush::PendingFlush;
use super::super::super::tlb_scope::mutation_asid;
use crate::arch::paging::descriptor;
use crate::memory::addr::VirtAddr;
use crate::memory::paging::constants::pte_address;
use crate::memory::paging::entry_store::store;
use crate::memory::paging::error::PagingResult;

impl PagingManager {
    pub(in super::super) fn update_pte(
        &self,
        va: VirtAddr,
        new_flags: u64,
    ) -> PagingResult<PendingFlush> {
        let (entry, size_bit) = self.leaf_for(va)?;
        // SAFETY: `leaf_for` returns a pointer to a present leaf entry (4 KiB,
        // or a block with its size bit, kept in `size_bit`) in a table of
        // the running root, through the directmap; the manager lock held
        // with &self means no other walker writes it meanwhile.
        unsafe {
            store(&mut *entry, descriptor::leaf(pte_address(*entry), new_flags | size_bit));
        }
        /*
         * One invalidation for one write, owed whatever the change: the entry
         * was present, so any cpu running the asid may cache it, and even a
         * widening leaves a peer faulting on its cached narrower entry.
         */
        let asid = mutation_asid(va, Some(crate::smp::percpu::active_asid()));
        Ok(PendingFlush::one_local_now(va, asid))
    }
}
