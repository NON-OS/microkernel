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

//! `PagingManager::map_page` and `map_page_fresh` over `map_leaf`, which
//! installs a leaf, records the mapping and statistics, and returns the
//! pending flush for the caller to commit after the lock.

use crate::memory::addr::{PhysAddr, VirtAddr};

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use crate::memory::paging::constants::page_align_down;
use crate::memory::paging::error::{PagingError, PagingResult};
use crate::memory::paging::stats::PagingStatistics;
use crate::memory::paging::types::{PageMapping, PagePermissions, PageSize};

impl PagingManager {
    /// Install a leaf. The invalidation it owes comes back to the caller,
    /// which commits it after releasing the manager lock.
    pub(in crate::memory::paging::manager) fn map_page(
        &mut self,
        virtual_addr: VirtAddr,
        physical_addr: PhysAddr,
        permissions: PagePermissions,
        size: PageSize,
        stats: &PagingStatistics,
    ) -> PagingResult<PendingFlush> {
        self.map_leaf(virtual_addr, physical_addr, permissions, size, stats, false)
    }

    /// As `map_page`, refused AlreadyMapped where a leaf is present.
    pub(in crate::memory::paging::manager) fn map_page_fresh(
        &mut self,
        virtual_addr: VirtAddr,
        physical_addr: PhysAddr,
        permissions: PagePermissions,
        stats: &PagingStatistics,
    ) -> PagingResult<PendingFlush> {
        self.map_leaf(virtual_addr, physical_addr, permissions, PageSize::Size4KiB, stats, true)
    }

    fn map_leaf(
        &mut self,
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

        // Each page a process maps costs a record in the kernel heap below. A
        // page of a process is refused while the free space of the heap is
        // under the floor, so what processes map can never leave the kernel
        // allocations nothing: before, a 1 GiB map took the last of the heap
        // and the next kernel allocation took the panic path. A PROT_NONE page
        // has no user bit and is a page of the process all the same.
        if crate::memory::heap::sizing::user_page_refused(
            permissions.contains(PagePermissions::USER)
                || crate::memory::layout::in_user_space(virtual_addr.as_u64()),
            crate::memory::heap::get_allocator().free_bytes(),
            crate::memory::heap::constants::USER_MAP_FLOOR,
        ) {
            return Err(PagingError::FrameAllocationFailed);
        }

        let pte_flags = permissions.to_pte_flags();
        let flush = self.install_mapping(virtual_addr, physical_addr, pte_flags, fresh)?;

        let mapping = PageMapping::new(virtual_addr, physical_addr, size, permissions);
        let page_addr = page_align_down(virtual_addr.as_u64());
        self.mappings.insert(super::super::core::record_key(page_addr), mapping);

        stats.record_mapping(permissions, size);

        Ok(flush)
    }
}
