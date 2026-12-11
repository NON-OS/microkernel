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

//! Paging queries: `translate_address`, `is_mapped`, mapping info and
//! permissions, the recorded active page table and the address-space count.

use super::globals::PAGING_MANAGER;
use crate::arch::run_without_interrupts as without_interrupts;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::types::{PageMapping, PagePermissions};
use crate::smp::lock_responsive;

pub fn translate_address(virtual_addr: VirtAddr) -> Option<PhysAddr> {
    without_interrupts(|| lock_responsive(&PAGING_MANAGER).translate_address(virtual_addr).ok())
}

pub fn is_mapped(virtual_addr: VirtAddr) -> bool {
    translate_address(virtual_addr).is_some()
}

pub fn get_mapping_info(virtual_addr: VirtAddr) -> Option<PageMapping> {
    without_interrupts(|| lock_responsive(&PAGING_MANAGER).get_mapping_info(virtual_addr).cloned())
}

pub fn get_page_permissions(virtual_addr: VirtAddr) -> Option<PagePermissions> {
    get_mapping_info(virtual_addr).map(|m| m.permissions)
}

// Active CR3 as recorded by the paging manager. `None` until
// `manager::api::init()` has run.
pub fn active_page_table() -> Option<PhysAddr> {
    without_interrupts(|| lock_responsive(&PAGING_MANAGER).active_page_table())
}

// Number of registered address spaces. Used by boot-time validation
// to confirm `create_kernel_address_space` ran inside `init()`.
pub fn address_spaces_count() -> usize {
    without_interrupts(|| lock_responsive(&PAGING_MANAGER).address_spaces_count())
}

// The asid of the calling cpu. One manager-wide value was whichever cpu switched
// last, so on more than one cpu a loader asked for "the active address space"
// could be handed another cpu and map an image into the wrong process.
pub fn active_asid() -> Option<u32> {
    if !super::init::is_initialized() {
        return None;
    }
    Some(crate::smp::percpu::active_asid())
}
