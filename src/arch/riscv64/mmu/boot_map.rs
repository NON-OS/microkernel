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

//! `init_mmu`: build the boot hart's kernel page tables from the boot info
//! and load their root.

use super::super::boot::info::{BootInfo, MemoryRegion, MemoryType};
use super::map::walk_to;
use super::mode::KERNEL_MMU_MODE;
use super::satp::{make_satp, write_satp};
use super::state::root_table;
use super::sv48::{Sv48, MEGA_PAGE_SIZE};
use super::{tlb, PageAttributes};

pub fn init_mmu(boot_info: &BootInfo) {
    // SAFETY: the boot hart, once, before any other hart runs: it builds the
    // kernel tables from the boot info and loads their root, which maps the
    // running kernel (setup_kernel_page_tables) and is never freed.
    unsafe {
        setup_kernel_page_tables(boot_info);
        /* KERNEL_MMU_MODE is checked at compile time to have an encoding. */
        let Some(satp) = make_satp(KERNEL_MMU_MODE, 0, root_table().ppn() as usize) else {
            return;
        };
        write_satp(satp);
    }
    tlb::flush_tlb_all();
}

unsafe fn setup_kernel_page_tables(boot_info: &BootInfo) {
    for region in boot_info.memory_map().iter() {
        map_region(region);
        map_direct(region);
    }
    // SAFETY: the boot hart, before satp names these tables.
    unsafe { super::image_map::map_image_and_devices(boot_info) };
}

unsafe fn map_region(region: &MemoryRegion) {
    let attrs = region_attrs(region.region_type);
    let mut phys = region.base;
    let end = region.base.saturating_add(region.size);
    while phys < end {
        map_mega(phys as usize, phys, &attrs);
        phys = phys.saturating_add(MEGA_PAGE_SIZE as u64);
    }
}

/// The region again at `DIRECTMAP_BASE + phys`, where shared code reads
/// memory it knows only by physical address: a page table first of all.
/// Read and write, never executable: nothing runs from this window.
unsafe fn map_direct(region: &MemoryRegion) {
    if matches!(region.region_type, MemoryType::DeviceMemory | MemoryType::Unusable) {
        return;
    }
    let attrs = PageAttributes::kernel_data();
    let base = crate::memory::layout::DIRECTMAP_BASE;
    let mut phys = region.base & !(MEGA_PAGE_SIZE as u64 - 1);
    let end = region.base.saturating_add(region.size);
    while phys < end {
        let Some(va) = base.checked_add(phys) else { return };
        map_mega(va as usize, phys, &attrs);
        phys = phys.saturating_add(MEGA_PAGE_SIZE as u64);
    }
}

fn region_attrs(kind: MemoryType) -> PageAttributes {
    match kind {
        MemoryType::Kernel => PageAttributes::kernel_code(),
        MemoryType::Available => PageAttributes::kernel_data(),
        _ => PageAttributes::kernel_rodata(),
    }
}

unsafe fn map_mega(va: usize, phys: u64, attrs: &PageAttributes) {
    // SAFETY: the caller of this fn is the boot map, editing the boot tables
    // before any other hart runs.
    if let Some(l1) = unsafe { walk_to(va, 1) } {
        l1.set_leaf(Sv48::vpn(va, 1), phys >> 12, attrs);
    }
}
