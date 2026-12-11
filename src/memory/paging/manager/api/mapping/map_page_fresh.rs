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

//! `map_page_fresh`: maps a 4 KiB page only where no leaf is present,
//! testing and writing under one lock hold so racing threads map it once.

use super::super::globals::{PAGING_MANAGER, PAGING_STATS};
use crate::arch::run_without_interrupts as without_interrupts;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::error::PagingResult;
use crate::memory::paging::types::PagePermissions;
use crate::smp::lock_responsive;

/// Map a 4 KiB page of the running address space where nothing is mapped:
/// AlreadyMapped, and nothing written, where a leaf is present. The test and
/// the write are one step under the manager lock, so of two threads backing
/// the same page one maps it and the other is refused.
pub fn map_page_fresh(
    virtual_addr: VirtAddr,
    physical_addr: PhysAddr,
    permissions: PagePermissions,
) -> PagingResult<()> {
    let flush = without_interrupts(|| {
        lock_responsive(&PAGING_MANAGER).map_page_fresh(
            virtual_addr,
            physical_addr,
            permissions,
            &PAGING_STATS,
        )
    })?;
    flush.commit();
    Ok(())
}
