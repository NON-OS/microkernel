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

//! Installing a leaf in an address space that is not running.

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use super::super::shootdown::ASID_KERNEL;
use super::super::tlb_scope::is_kernel_half;
use super::tables::{direct, last_at};
use crate::arch::paging::descriptor;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::*;
use crate::memory::paging::entry_store::store;
use crate::memory::paging::error::{PagingError, PagingResult};

impl PagingManager {
    /// Write `asid` leaf for `va`. A `fresh` leaf is refused, AlreadyMapped
    /// and with nothing written, where one is present: a page backed for a
    /// new image or stack over a page already mapped replaced its leaf and
    /// left its frame held by nothing (NKA-2026-042).
    pub(in crate::memory::paging::manager) fn install_mapping_in_asid(
        &self,
        asid: u32,
        va: VirtAddr,
        pa: PhysAddr,
        flags: u64,
        fresh: bool,
    ) -> PagingResult<PendingFlush> {
        let address_space =
            self.address_spaces.get(&asid).ok_or(PagingError::AddressSpaceNotFound)?;
        let va_val = va.as_u64();
        let cr3 =
            PhysAddr::new(crate::arch::paging::root_in(address_space.cr3_value.as_u64(), va_val));
        /*
         * SAFETY: cr3 is the root of `asid`, an address space this
         * manager keeps, and this walker runs under the manager lock its
         * caller holds (map_leaf_in_asid takes the manager mutably), so the
         * tables it reaches change under no one else; the leaf write lands
         * in the last-level table `last_at` reached, never in a block
         * frame.
         */
        let replaced = unsafe {
            let l1 = &mut *last_at(&mut direct(), cr3, va_val, true, PagingError::AlreadyMapped)?;
            let l1_idx = pt_index(va_val);
            let old = l1[l1_idx];
            if fresh && pte_is_present(old) {
                return Err(PagingError::AlreadyMapped);
            }
            store(&mut l1[l1_idx], descriptor::leaf(pa.as_u64(), flags));
            pte_is_present(old)
        };

        /*
         * Scoped by the asid that changed, and owed whether or not this cpu
         * is running it; nothing remote is owed when the entry was absent.
         */
        let scope = if is_kernel_half(va) { ASID_KERNEL } else { asid };
        Ok(PendingFlush::after_install(va, scope, replaced))
    }
}
