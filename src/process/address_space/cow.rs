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

//! Marking the user pages of an address space copy-on-write after a fork:
//! every writable user leaf at every level loses write and takes COW.

use super::types::{pte_flags, AddressSpace, PageTable, KERNEL_SPACE_START};
use crate::memory::addr::PhysAddr;

pub fn mark_cow_pages(space: &mut AddressSpace) -> Result<(), &'static str> {
    let pml4_ptr = (space.pml4_phys.as_u64() + KERNEL_SPACE_START) as *mut PageTable;

    for pml4_idx in 0..256 {
        // SAFETY: space.pml4_phys is a valid page table address from the AddressSpace.
        // Adding KERNEL_SPACE_START converts physical to kernel virtual address.
        // We only modify user-space entries (0-255) and check presence before access.
        unsafe {
            let pml4_entry = (*pml4_ptr).entry(pml4_idx);
            if pml4_entry.is_present() {
                mark_cow_pdpt(pml4_entry.phys_addr())?;
            }
        }
    }

    Ok(())
}

fn mark_cow_pdpt(pdpt_phys: PhysAddr) -> Result<(), &'static str> {
    let pdpt_ptr = (pdpt_phys.as_u64() + KERNEL_SPACE_START) as *mut PageTable;

    for i in 0..512 {
        // SAFETY: pdpt_phys is a valid page table address from a present PML4 entry.
        // Adding KERNEL_SPACE_START converts physical to kernel virtual address.
        // Removing WRITABLE flag triggers COW faults on write attempts.
        unsafe {
            let entry = (*pdpt_ptr).entry_mut(i);
            if entry.is_present() && !entry.is_huge_page() {
                mark_cow_pd(entry.phys_addr())?;
            } else if entry.is_present() && entry.is_huge_page() {
                entry.set_flags(entry.flags() & !pte_flags::WRITABLE);
            }
        }
    }

    Ok(())
}

fn mark_cow_pd(pd_phys: PhysAddr) -> Result<(), &'static str> {
    let pd_ptr = (pd_phys.as_u64() + KERNEL_SPACE_START) as *mut PageTable;

    for i in 0..512 {
        // SAFETY: pd_phys is a valid page table address from a present PDPT entry.
        // Adding KERNEL_SPACE_START converts physical to kernel virtual address.
        // Removing WRITABLE flag triggers COW faults on write attempts.
        unsafe {
            let entry = (*pd_ptr).entry_mut(i);
            if entry.is_present() && !entry.is_huge_page() {
                mark_cow_pt(entry.phys_addr())?;
            } else if entry.is_present() && entry.is_huge_page() {
                entry.set_flags(entry.flags() & !pte_flags::WRITABLE);
            }
        }
    }

    Ok(())
}

fn mark_cow_pt(pt_phys: PhysAddr) -> Result<(), &'static str> {
    let pt_ptr = (pt_phys.as_u64() + KERNEL_SPACE_START) as *mut PageTable;

    for i in 0..512 {
        // SAFETY: pt_phys is a valid page table address from a present PD entry.
        // Adding KERNEL_SPACE_START converts physical to kernel virtual address.
        // Removing WRITABLE flag triggers COW faults on write attempts.
        unsafe {
            let entry = (*pt_ptr).entry_mut(i);
            if entry.is_present() {
                entry.set_flags(entry.flags() & !pte_flags::WRITABLE);
            }
        }
    }

    Ok(())
}
