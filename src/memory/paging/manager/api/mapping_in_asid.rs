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

//! `map_page_in_asid` and its kin: map and unmap pages in a named address
//! space rather than the running one, under the paging lock with the flush
//! committed afterwards.

use super::globals::{PAGING_MANAGER, PAGING_STATS};
#[cfg(not(target_arch = "x86_64"))]
use crate::arch::run_without_interrupts as without_interrupts;
#[cfg(target_arch = "x86_64")]
use crate::arch::x86_64::idt::without_interrupts;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::error::PagingResult;
use crate::memory::paging::types::{PagePermissions, PageSize};
use crate::smp::lock_responsive;

pub fn map_page_in_asid(
    asid: u32,
    virtual_addr: VirtAddr,
    physical_addr: PhysAddr,
    permissions: PagePermissions,
) -> PagingResult<()> {
    let flush = without_interrupts(|| {
        lock_responsive(&PAGING_MANAGER).map_page_in_asid(
            asid,
            virtual_addr,
            physical_addr,
            permissions,
            PageSize::Size4KiB,
            &PAGING_STATS,
        )
    })?;
    /*
     * After the lock; a leaf that was absent owes nothing remote.
     */
    flush.commit();
    Ok(())
}

/// Map a fresh page into `asid` where nothing is mapped: AlreadyMapped, and
/// nothing written, where a leaf is present (NKA-2026-042).
pub fn map_page_fresh_in_asid(
    asid: u32,
    virtual_addr: VirtAddr,
    physical_addr: PhysAddr,
    permissions: PagePermissions,
) -> PagingResult<()> {
    let flush = without_interrupts(|| {
        lock_responsive(&PAGING_MANAGER).map_page_fresh_in_asid(
            asid,
            virtual_addr,
            physical_addr,
            permissions,
            &PAGING_STATS,
        )
    })?;
    flush.commit();
    Ok(())
}

pub fn unmap_page_in_asid(
    asid: u32,
    virtual_addr: VirtAddr,
    permissions: PagePermissions,
) -> PagingResult<PhysAddr> {
    let (frame, flush) = without_interrupts(|| {
        lock_responsive(&PAGING_MANAGER).unmap_page_in_asid(
            asid,
            virtual_addr,
            permissions,
            PageSize::Size4KiB,
            &PAGING_STATS,
        )
    })?;
    /*
     * Before the frame goes back to the caller, which may free it.
     */
    flush.commit();
    Ok(frame)
}

pub fn translate_in_asid(asid: u32, virtual_addr: VirtAddr) -> Option<PhysAddr> {
    without_interrupts(|| lock_responsive(&PAGING_MANAGER).translate_in_asid(asid, virtual_addr))
}
