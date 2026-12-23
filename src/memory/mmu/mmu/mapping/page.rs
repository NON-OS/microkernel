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

//! `MMU::map_single_page`: refuses W^X permissions, walks the four table
//! levels from the running root, allocating and zeroing missing tables and
//! refusing large-page blocks, then writes the leaf entry.

use super::super::super::constants::*;
use super::super::super::error::{MmuError, MmuResult};
use super::super::super::types::PagePermissions;
use super::super::core::MMU;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::entry_store::store;

impl MMU {
    pub(super) fn map_single_page(
        &self,
        pml4_virt: VirtAddr,
        virt_addr: VirtAddr,
        phys_addr: PhysAddr,
        permissions: PagePermissions,
    ) -> MmuResult<()> {
        if permissions.is_wx_violation() {
            return Err(MmuError::WXViolation);
        }
        let pml4_idx = pml4_index(virt_addr.as_u64());
        let pdpt_idx = pdpt_index(virt_addr.as_u64());
        let pd_idx = pd_index(virt_addr.as_u64());
        let pt_idx = pt_index(virt_addr.as_u64());
        /*
         * SAFETY: pml4_virt is the directmap view of the running root (the
         * caller read CR3); each further table is a frame allocated here and
         * zeroed before its entry is written, or the address in a present
         * entry checked not to be a 1 GiB or 2 MiB block, so a block data
         * frame is never taken for a table. Indices are below 512.
         */
        unsafe {
            let pml4_table = pml4_virt.as_mut_ptr::<u64>();
            let pml4_entry_ptr = pml4_table.add(pml4_idx);
            let pdpt_phys = if !pte_is_present(*pml4_entry_ptr) {
                let f = self.allocate_page_table_frame()?;
                core::ptr::write_bytes(
                    self.frame_to_virt(f).as_mut_ptr::<u64>(),
                    0,
                    PAGE_TABLE_ENTRIES,
                );
                store(&mut *pml4_entry_ptr, f.as_u64() | PTE_PRESENT | PTE_WRITABLE);
                f
            } else {
                PhysAddr::new(pte_address(*pml4_entry_ptr))
            };
            let pdpt_virt = self.frame_to_virt(pdpt_phys);
            let pdpt_entry_ptr = pdpt_virt.as_mut_ptr::<u64>().add(pdpt_idx);
            let pd_phys = if !pte_is_present(*pdpt_entry_ptr) {
                let f = self.allocate_page_table_frame()?;
                core::ptr::write_bytes(
                    self.frame_to_virt(f).as_mut_ptr::<u64>(),
                    0,
                    PAGE_TABLE_ENTRIES,
                );
                store(&mut *pdpt_entry_ptr, f.as_u64() | PTE_PRESENT | PTE_WRITABLE);
                f
            } else if *pdpt_entry_ptr & PTE_HUGE_PAGE != 0 {
                return Err(MmuError::BlockMapped);
            } else {
                PhysAddr::new(pte_address(*pdpt_entry_ptr))
            };
            let pd_virt = self.frame_to_virt(pd_phys);
            let pd_entry_ptr = pd_virt.as_mut_ptr::<u64>().add(pd_idx);
            let pt_phys = if !pte_is_present(*pd_entry_ptr) {
                let f = self.allocate_page_table_frame()?;
                core::ptr::write_bytes(
                    self.frame_to_virt(f).as_mut_ptr::<u64>(),
                    0,
                    PAGE_TABLE_ENTRIES,
                );
                store(&mut *pd_entry_ptr, f.as_u64() | PTE_PRESENT | PTE_WRITABLE);
                f
            } else if *pd_entry_ptr & PTE_HUGE_PAGE != 0 {
                return Err(MmuError::BlockMapped);
            } else {
                PhysAddr::new(pte_address(*pd_entry_ptr))
            };
            let pt_virt = self.frame_to_virt(pt_phys);
            store(
                &mut *pt_virt.as_mut_ptr::<u64>().add(pt_idx),
                permissions.to_pte(phys_addr.as_u64()).to_raw(),
            );
        }
        self.page_tables.lock().insert(virt_addr.as_u64(), permissions.to_pte(phys_addr.as_u64()));
        Ok(())
    }
}
