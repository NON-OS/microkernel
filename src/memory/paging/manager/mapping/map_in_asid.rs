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

use crate::memory::addr::{PhysAddr, VirtAddr};

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use crate::memory::paging::error::{PagingError, PagingResult};
use crate::memory::paging::stats::PagingStatistics;
use crate::memory::paging::types::{PagePermissions, PageSize};

impl PagingManager {
    pub(in crate::memory::paging::manager) fn map_page_in_asid(
        &mut self,
        asid: u32,
        virtual_addr: VirtAddr,
        physical_addr: PhysAddr,
        permissions: PagePermissions,
        size: PageSize,
        stats: &PagingStatistics,
    ) -> PagingResult<PendingFlush> {
        self.map_leaf_in_asid(asid, virtual_addr, physical_addr, permissions, size, stats, false)
    }

    /// As `map_page_in_asid`, refused AlreadyMapped where a leaf is present.
    pub(in crate::memory::paging::manager) fn map_page_fresh_in_asid(
        &mut self,
        asid: u32,
        virtual_addr: VirtAddr,
        physical_addr: PhysAddr,
        permissions: PagePermissions,
        stats: &PagingStatistics,
    ) -> PagingResult<PendingFlush> {
        let size = PageSize::Size4KiB;
        self.map_leaf_in_asid(asid, virtual_addr, physical_addr, permissions, size, stats, true)
    }

    #[allow(clippy::too_many_arguments)]
    fn map_leaf_in_asid(
        &mut self,
        asid: u32,
        virtual_addr: VirtAddr,
        physical_addr: PhysAddr,
        permissions: PagePermissions,
        size: PageSize,
        stats: &PagingStatistics,
        fresh: bool,
    ) -> PagingResult<PendingFlush> {
        if !self.initialized {
            return Err(PagingError::NotInitialized);
        }
        /*
         * Copy-on-write shares one frame between spaces, and nothing counts
         * its holders yet: the CoW fault replaces the shared leaf without
         * releasing it and teardown frees every leaf, so two exits would
         * free the frame twice. No such mapping is made until a share count
         * exists.
         */
        if permissions.contains(PagePermissions::COW) {
            return Err(PagingError::PermissionDenied);
        }
        if permissions.is_wx_violation() {
            return Err(PagingError::WXViolation);
        }
        let pte_flags = permissions.to_pte_flags();
        let flush =
            self.install_mapping_in_asid(asid, virtual_addr, physical_addr, pte_flags, fresh)?;
        stats.record_mapping(permissions, size);
        Ok(flush)
    }
}
