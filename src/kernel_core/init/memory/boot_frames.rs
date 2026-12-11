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
//! memory map, the command line and the modules array (boot_ranges.rs). The map files them as loader data,
//! which reserve_gaps keeps already; reserving them here as well means a
//! map that misfiled one cannot have the allocator hand it out and zero it.

use crate::boot::handoff::BootHandoffV1;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::phys::reserve;

use super::boot_ranges::{cmdline_len, ranges, Stood};

const PAGE: u64 = 0x1000;

/// Reserve them all. False when the page tables could not be read whole:
/// the boot cannot then know which frames the CPU is walking.
pub(super) fn reserve_boot_frames(handoff: &BootHandoffV1) -> bool {
    let here = 0u8;
    let m = &handoff.mmap;
    let cmd = handoff.cmdline_ptr;
    let module = core::mem::size_of::<crate::boot::handoff::Module>() as u64;
    let stood = Stood {
        sp: core::hint::black_box(core::ptr::addr_of!(here)) as u64,
        handoff: (handoff as *const BootHandoffV1 as u64, core::mem::size_of::<BootHandoffV1>() as u64),
        mmap: (m.ptr, (m.entry_size as u64).saturating_mul(m.entry_count as u64)),
        cmdline: (cmd, if cmd == 0 { 0 } else { cmdline_len(cmd, &read_byte) }),
        modules: (handoff.modules.ptr, (handoff.modules.count as u64).saturating_mul(module)),
    };
    let (virt, phys) = ranges(&stood);
    virt.into_iter().for_each(|(a, b)| reserve_virt(a, b));
    phys.into_iter().for_each(|(a, b)| reserve(a, b));
    match super::table_walk::table_frames(crate::arch::paging::read_root(), &read_entry) {
        Some(frames) => {
            frames.into_iter().for_each(|f| reserve(f, f + PAGE));
            true
        }
        None => false,
    }
}

/// One byte at physical `at`, through the direct map.
fn read_byte(at: u64) -> Option<u8> {
    let va = crate::memory::unified::phys_to_virt(PhysAddr::new(at))?;
    // SAFETY: phys_to_virt gave a direct-map address, and the direct map
    // maps every frame below its size; a one-byte read of the loader
    // command line, which it left in its own data, changes nothing.
    Some(unsafe { core::ptr::read_volatile(va.as_u64() as *const u8) })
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
