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

use super::cow::mark_cow_pages;
use super::frame_ref::{is_device_leaf, share_frame};
use super::tlb::flush_tlb_everywhere;
use super::types::{AddressSpace, PageTable, PageTableEntry, KERNEL_SPACE_START};
use crate::memory::addr::PhysAddr;

impl AddressSpace {
    pub fn clone_for_fork(&mut self, new_pid: u64) -> Result<Self, &'static str> {
        let mut new_space = AddressSpace::new(new_pid)?;

        clone_page_tables(self.pml4_phys, new_space.pml4_phys)?;
        mark_cow_pages(&mut new_space)?;
        mark_cow_pages(self)?;
        flush_tlb_everywhere(self.pcid);

        for vma in self.vmas.iter_mut() {
            vma.cow = true;
            new_space.vmas.push(vma.clone());
        }

        new_space.brk = self.brk;
        new_space.brk_max = self.brk_max;
        new_space.mmap_base = self.mmap_base;
        new_space.stack_start = self.stack_start;
        new_space.stack_end = self.stack_end;

        Ok(new_space)
    }
}

pub fn clone_page_tables(src_pml4: PhysAddr, dst_pml4: PhysAddr) -> Result<(), &'static str> {
    clone_entries(src_pml4, dst_pml4, 4, 256)
}

fn clone_entries(
    src_phys: PhysAddr,
    dst_phys: PhysAddr,
    level: u8,
    count: usize,
) -> Result<(), &'static str> {
    let src_ptr = (src_phys.as_u64() + KERNEL_SPACE_START) as *const PageTable;
    let dst_ptr = (dst_phys.as_u64() + KERNEL_SPACE_START) as *mut PageTable;

    for i in 0..count {
        // SAFETY: src_phys is the parent PML4 or a table reached from one of its
        // present entries; dst_phys is the child PML4 or a table this walk
        // allocated and linked into it. Adding KERNEL_SPACE_START converts physical
        // to kernel virtual address. A new table is linked before it is filled and
        // a leaf is copied only after its frame reference is taken, so on any error
        // the teardown of the child sees exactly the tables and references it holds.
        unsafe {
            let src_entry = *(*src_ptr).entry(i);
            if !src_entry.is_present() {
                continue;
            }
            if level > 1 && !src_entry.is_huge_page() {
                let table = alloc_table()?;
                *(*dst_ptr).entry_mut(i) = PageTableEntry::new(table, src_entry.flags());
                clone_entries(src_entry.phys_addr(), table, level - 1, 512)?;
            } else {
                if !is_device_leaf(src_entry, level > 1) {
                    share_frame(src_entry.phys_addr())?;
                }
                *(*dst_ptr).entry_mut(i) = src_entry;
            }
        }
    }

    Ok(())
}

fn alloc_table() -> Result<PhysAddr, &'static str> {
    let frame = crate::memory::phys::alloc(crate::memory::phys::AllocFlags::empty())
        .ok_or("Failed to allocate page table clone")?;

    // SAFETY: frame was just allocated from the frame allocator. Adding
    // KERNEL_SPACE_START converts physical to kernel virtual address, and a
    // zeroed PageTable is a valid empty table.
    unsafe {
        (*((frame.0 + KERNEL_SPACE_START) as *mut PageTable)).zero();
    }

    Ok(PhysAddr::new(frame.0))
}
