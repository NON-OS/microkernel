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

//! Frames the running kernel stands on, reserved by what they are: the
//! loader stack under us, every page table CR3 names, the handoff, the
//! memory map and the command line. The map files them as loader data,
//! which reserve_gaps keeps already; reserving them here as well means a
//! map that misfiled one cannot have the allocator hand it out and zero it.

use crate::boot::handoff::BootHandoffV1;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::phys::reserve;

const PAGE: u64 = 0x1000;
/// The stack of the loader is 16 pages (nonos-bootloader handoff/prepare/alloc.rs)
/// and the stack pointer lies inside it: this much either side covers it.
const STACK_REACH: u64 = 16 * PAGE;

/// Reserve them all. False when the page tables could not be read whole:
/// the boot cannot then know which frames the CPU is walking.
pub(super) fn reserve_boot_frames(handoff: &BootHandoffV1) -> bool {
    let here = 0u8;
    let sp = core::hint::black_box(core::ptr::addr_of!(here)) as u64 & !(PAGE - 1);
    reserve_virt(sp.saturating_sub(STACK_REACH), sp.saturating_add(STACK_REACH));
    let at = handoff as *const BootHandoffV1 as u64;
    reserve_virt(at, at.saturating_add(core::mem::size_of::<BootHandoffV1>() as u64));
    let m = &handoff.mmap;
    let map_len = (m.entry_size as u64).saturating_mul(m.entry_count as u64);
    reserve(m.ptr, m.ptr.saturating_add(map_len));
    if handoff.cmdline_ptr != 0 {
        reserve(handoff.cmdline_ptr, handoff.cmdline_ptr.saturating_add(PAGE));
    }
    match super::table_walk::table_frames(crate::arch::paging::read_root(), &read_entry) {
        Some(frames) => {
            frames.into_iter().for_each(|f| reserve(f, f + PAGE));
            true
        }
        None => false,
    }
}

/// Reserve the frame of each mapped page of `[start, end)`.
fn reserve_virt(start: u64, end: u64) {
    let mut va = start & !(PAGE - 1);
    while va < end {
        if let Some(pa) = crate::memory::paging::translate_address(VirtAddr::new(va)) {
            let f = pa.as_u64() & !(PAGE - 1);
            reserve(f, f + PAGE);
        }
        va += PAGE;
    }
}

/// Entry `index` of the table at physical `table`, through the direct map.
fn read_entry(table: u64, index: usize) -> Option<u64> {
    let at = table.checked_add(index as u64 * 8)?;
    let va = crate::memory::unified::phys_to_virt(PhysAddr::new(at))?;
    // SAFETY: phys_to_virt gave a direct-map address, and the direct map
    // maps every frame below its size; `at` is 8-aligned (a frame plus a
    // multiple of 8) inside a table the CPU walks, so a u64 read of it is
    // in bounds and changes nothing.
    Some(unsafe { core::ptr::read_volatile(va.as_u64() as *const u64) })
}
