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

//! `PagingManager::update_page_flags`: refuses W^X, rewrites a recorded
//! the permissions of the mapping while keeping its memory-type bits (device,
//! uncached, write-through), and returns the flush owed.

use crate::memory::addr::VirtAddr;

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use crate::memory::paging::constants::page_align_down;
use crate::memory::paging::error::{PagingError, PagingResult};
use crate::memory::paging::stats::PagingStatistics;
use crate::memory::paging::types::PagePermissions;

impl PagingManager {
    pub(in crate::memory::paging::manager) fn update_page_flags(
        &mut self,
        virtual_addr: VirtAddr,
        new_permissions: PagePermissions,
        stats: &PagingStatistics,
    ) -> PagingResult<PendingFlush> {
        if new_permissions.is_wx_violation() {
            return Err(PagingError::WXViolation);
        }

        let page_addr = page_align_down(virtual_addr.as_u64());

        let key = super::super::core::record_key(page_addr);
        let mapping = self.mappings.get_mut(&key).ok_or(PagingError::PageNotMapped)?;

        // A protection change is not a memory-type change. Rebuilt from the
        // caller permissions alone, a register page loses DEVICE and NO_CACHE
        // and is remapped as cached RAM: gathered, merged and read ahead.
        let memory = PagePermissions::NO_CACHE
            .union(PagePermissions::WRITE_THROUGH)
            .union(PagePermissions::DEVICE);
        let kept = PagePermissions::from_bits(mapping.permissions.bits() & memory.bits());
        let new_permissions = new_permissions.remove(memory).union(kept);
        mapping.permissions = new_permissions;

        let pte_flags = new_permissions.to_pte_flags();
        let flush = self.update_pte(virtual_addr, pte_flags)?;

        stats.record_modification();

        Ok(flush)
    }
}
