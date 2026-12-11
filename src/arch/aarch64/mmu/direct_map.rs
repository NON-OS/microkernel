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

//! The direct map of the kernel: every physical page of RAM reachable at its
//! address plus `KERNEL_SPACE_START`.
//!
//! Shared code turns a physical address into a pointer by adding that constant,
//! which is how the paging manager reads a page table it has only the physical
//! address of. Without this the first such read faults on an address nothing
//! describes, and the identity map alone cannot serve it: the two windows differ
//! by more than the top bits, so they need separate tables.

use core::sync::atomic::{AtomicU64, Ordering};

use super::geometry::{BLOCK_2M, ENTRIES, GIB};
use super::l1_span::{l2_for, Half};
use super::{cut_l3, image_map, kernel_va, PageAttributes};

/// The first physical address the direct map could not reach, or `u64::MAX`.
static DIRECT_END: AtomicU64 = AtomicU64::new(u64::MAX);

/// Where the direct map stops covering RAM. The physical allocator is held
/// below it: a frame it cannot reach would fault on first use.
pub fn direct_map_end() -> u64 {
    DIRECT_END.load(Ordering::Relaxed)
}

/// Map `[base, base + size)` into the direct window with 2 MiB blocks.
/// `KERNEL_SPACE_START` is 512 GiB aligned, so each 512 GiB of physical
/// address space has a level 0 entry of its own (`l1_span`).
///
/// # Safety
///
/// Boot CPU, before these tables are live.
pub(super) unsafe fn map_direct_range(base: u64, size: u64) {
    // Writable and execute-never: this window exists to read and write memory
    // the kernel knows only by physical address, never to run from.
    let attrs = PageAttributes::kernel_data();
    let mut phys = base & !(BLOCK_2M - 1);
    let end = base.saturating_add(size);
    while phys < end {
        let l1_idx = (phys / GIB) as usize;
        let l2 = l2_for(phys, Half::Direct);
        let Some(l2) = l2 else {
            // Boot builds the tables on the boot CPU alone, before
            // translation: a load and a store, no atomic minimum.
            if phys < DIRECT_END.load(Ordering::Relaxed) {
                DIRECT_END.store(phys, Ordering::Relaxed);
            }
            return;
        };
        let l2_idx = ((phys / BLOCK_2M) % ENTRIES as u64) as usize;
        // The blocks of the image keep the page-by-page permissions they have one
        // to one: the kernel runs from here once it moves, so text must stay
        // executable and read only, and nothing else of it executable.
        if !image_map::overlaps_image(phys) {
            let cut = cut_l3::cut_inside(phys)
                && cut_l3::map_cut_block(l2, l2_idx, phys, Half::Direct, &attrs);
            if !cut {
                l2.set_block(l2_idx, phys, &attrs);
            }
        } else if !image_map::map_image_block(l2, l1_idx, l2_idx, phys, &attrs) {
            l2.set_block(l2_idx, phys, &attrs);
            kernel_va::high_short();
        }
        phys = phys.saturating_add(BLOCK_2M);
    }
}
