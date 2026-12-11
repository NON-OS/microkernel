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

//! Dropping a mapping from the running address space and its record.

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::page_align_down;
use crate::memory::paging::error::{PagingError, PagingResult};
use crate::memory::paging::types::{PagePermissions, PageSize};

impl PagingManager {
    pub(in crate::memory::paging::manager) fn unmap_page(
        &mut self,
        virtual_addr: VirtAddr,
    ) -> PagingResult<(PhysAddr, Option<(PagePermissions, PageSize)>, PendingFlush)> {
        if !self.initialized {
            return Err(PagingError::NotInitialized);
        }
        // The tables first of the caller: a leaf this call does not clear
        // keeps its record, and the record goes only with the leaf.
        let (physical_addr, flush) = self.remove_mapping(virtual_addr)?;
        let page_addr = page_align_down(virtual_addr.as_u64());
        let record = self.mappings.remove(&super::super::core::record_key(page_addr));
        Ok((physical_addr, record.map(|m| (m.permissions, m.size)), flush))
    }
}
