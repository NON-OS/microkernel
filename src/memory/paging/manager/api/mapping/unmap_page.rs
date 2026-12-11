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

//! `unmap_page`: removes the leaf of one page under the paging lock, commits the
//! TLB flush, records the unmapping in `PAGING_STATS` and returns the frame.

use super::super::globals::{PAGING_MANAGER, PAGING_STATS};
use crate::arch::run_without_interrupts as without_interrupts;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::error::PagingResult;
use crate::smp::lock_responsive;

pub fn unmap_page(virtual_addr: VirtAddr) -> PagingResult<PhysAddr> {
    let (phys, record, flush) =
        without_interrupts(|| lock_responsive(&PAGING_MANAGER).unmap_page(virtual_addr))?;
    flush.commit();
    if let Some((perms, size)) = record {
        PAGING_STATS.record_unmapping(perms, size);
    }
    Ok(phys)
}
