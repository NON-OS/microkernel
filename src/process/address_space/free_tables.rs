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

//! Freeing the user page tables of an address space at teardown: each level
//! table frames, and the frames its leaves held, released.

use super::frame_ref::release_frame;
use super::types::{PageTable, HUGE_PAGE_SIZE, KERNEL_SPACE_START, LARGE_PAGE_SIZE, PAGE_SIZE};
use crate::memory::addr::PhysAddr;

pub fn free_user_page_tables(pml4_phys: PhysAddr) {
    let pml4_ptr = (pml4_phys.as_u64() + KERNEL_SPACE_START) as *mut PageTable;

    for i in 0..256 {
        // SAFETY: pml4_phys is a valid page table address. Adding KERNEL_SPACE_START
        // converts physical to kernel virtual address. We only free user-space entries
        // (0-255) to avoid freeing kernel mappings which are shared.
        unsafe {
            let entry = (*pml4_ptr).entry(i);
            if entry.is_present() {
                free_pdpt(entry.phys_addr());
            }
        }
    }

    let _ = crate::memory::phys::free(crate::memory::phys::Frame(pml4_phys.as_u64()));
}

fn free_pdpt(pdpt_phys: PhysAddr) {
    let pdpt_ptr = (pdpt_phys.as_u64() + KERNEL_SPACE_START) as *const PageTable;

    for i in 0..512 {
        // SAFETY: pdpt_phys is a valid page table address from a present PML4 entry.
        // Adding KERNEL_SPACE_START converts physical to kernel virtual address.
        // We check for huge pages to avoid treating 1GB pages as table pointers.
        unsafe {
            let entry = (*pdpt_ptr).entry(i);
            if entry.is_present() && !entry.is_huge_page() {
                free_pd(entry.phys_addr());
            } else if entry.is_present() {
                release_frame(*entry, (HUGE_PAGE_SIZE / PAGE_SIZE) as usize);
            }
        }
    }

    let _ = crate::memory::phys::free(crate::memory::phys::Frame(pdpt_phys.as_u64()));
}

fn free_pd(pd_phys: PhysAddr) {
    let pd_ptr = (pd_phys.as_u64() + KERNEL_SPACE_START) as *const PageTable;

    for i in 0..512 {
        // SAFETY: pd_phys is a valid page table address from a present PDPT entry.
        // Adding KERNEL_SPACE_START converts physical to kernel virtual address.
        // We check for huge pages to avoid treating 2MB pages as table pointers.
        unsafe {
            let entry = (*pd_ptr).entry(i);
            if entry.is_present() && !entry.is_huge_page() {
                free_pt(entry.phys_addr());
            } else if entry.is_present() {
                release_frame(*entry, (LARGE_PAGE_SIZE / PAGE_SIZE) as usize);
            }
        }
    }

    let _ = crate::memory::phys::free(crate::memory::phys::Frame(pd_phys.as_u64()));
}

fn free_pt(pt_phys: PhysAddr) {
    let pt_ptr = (pt_phys.as_u64() + KERNEL_SPACE_START) as *const PageTable;

    for i in 0..512 {
        // SAFETY: pt_phys is a valid page table address from a present PD entry.
        // Adding KERNEL_SPACE_START converts physical to kernel virtual address.
        // Every present entry at this level maps a 4KB frame, never a table.
        unsafe {
            let entry = (*pt_ptr).entry(i);
            if entry.is_present() {
                release_frame(*entry, 1);
            }
        }
    }

    let _ = crate::memory::phys::free(crate::memory::phys::Frame(pt_phys.as_u64()));
}
