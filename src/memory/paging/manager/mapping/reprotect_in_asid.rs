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

//! `PagingManager::reprotect_in_asid`: new permissions for one present
//! 4 KiB leaf of an address space, its frame kept, as
//! protection/update.rs does for the running space: the memory-type bits
//! of the leaf and of its record stay (reprotect_bits.rs), and the record
//! follows the leaf.

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use super::reprotect_bits::reprotect_bits;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::{page_align_down, pte_address, pte_memory_type};
use crate::memory::paging::error::{PagingError, PagingResult};
use crate::memory::paging::stats::PagingStatistics;
use crate::memory::paging::types::PagePermissions;

impl PagingManager {
    /// Refused, with nothing written, where `va` has no present 4 KiB leaf
    /// (absent, or inside a larger block), where `judged` names a frame and
    /// the leaf maps another (the page changed since it was judged), and for
    /// write with execute or copy-on-write, as every install is.
    pub(in crate::memory::paging::manager) fn reprotect_in_asid(
        &mut self,
        asid: u32,
        va: VirtAddr,
        permissions: PagePermissions,
        judged: Option<PhysAddr>,
        stats: &PagingStatistics,
    ) -> PagingResult<PendingFlush> {
        if !self.initialized {
            return Err(PagingError::NotInitialized);
        }
        if permissions.contains(PagePermissions::COW) {
            return Err(PagingError::PermissionDenied);
        }
        if permissions.is_wx_violation() {
            return Err(PagingError::WXViolation);
        }
        let entry = self.leaf_in_asid(asid, va).ok_or(PagingError::PageNotMapped)?;
        let frame = PhysAddr::new(pte_address(entry));
        if judged.is_some_and(|j| j.as_u64() & !0xFFF != frame.as_u64() & !0xFFF) {
            return Err(PagingError::PermissionDenied);
        }
        let root = self.address_spaces.get(&asid).ok_or(PagingError::AddressSpaceNotFound)?;
        let page = page_align_down(va.as_u64());
        let key = (crate::arch::paging::root_in(root.cr3_value.as_u64(), page) & !0xFFF, page);
        let recorded = self.mappings.get(&key).map(|m| m.permissions);
        let leaf = PagePermissions::memory_type_of_pte(pte_memory_type(entry));
        let permissions = reprotect_bits(permissions, recorded, leaf);
        let flush =
            self.install_mapping_in_asid(asid, va, frame, permissions.to_pte_flags(), false)?;
        if let Some(mapping) = self.mappings.get_mut(&key) {
            mapping.permissions = permissions;
        }
        stats.record_modification();
        Ok(flush)
    }
}
