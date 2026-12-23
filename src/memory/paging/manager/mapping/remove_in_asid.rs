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

//! `remove_mapping_in_asid`: walks the root of a named address space to the
//! last-level table, refusing blocks, clears the leaf and returns its frame
//! with the flush it owes.

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use super::super::shootdown::ASID_KERNEL;
use super::super::tlb_scope::is_kernel_half;
use super::tables::{direct, last_at};
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::*;
use crate::memory::paging::entry_store::store;
use crate::memory::paging::error::{PagingError, PagingResult};

impl PagingManager {
    pub(in crate::memory::paging::manager) fn remove_mapping_in_asid(
        &self,
        asid: u32,
        va: VirtAddr,
    ) -> PagingResult<(PhysAddr, PendingFlush)> {
        let address_space =
            self.address_spaces.get(&asid).ok_or(PagingError::AddressSpaceNotFound)?;
        let va_val = va.as_u64();
        let cr3 =
            PhysAddr::new(crate::arch::paging::root_in(address_space.cr3_value.as_u64(), va_val));
        /*
         * SAFETY: cr3 is the root of `asid`, an address space this manager
         * keeps, and this walker runs under the manager lock its caller
         * holds, so the tables it reaches change under no one else; the leaf
         * cleared is in the last-level table `last_at` reached, and a block
         * on the way is refused before anything is read as a table.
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
         * Unconditional, and skipping it costs most here: the caller frees the
         * frame this returns, so a core still running the guest reads and
         * writes it after the allocator has handed it to somebody else, one
         * process silently editing the memory of another with nothing in either of
         * them wrong. Owed, not paid: the api entry commits it after the
         * manager lock is released and before it hands the frame back.
         */
        let scope = if is_kernel_half(va) { ASID_KERNEL } else { asid };
        Ok((pa, PendingFlush::one_local_now(va, scope)))
    }
}
