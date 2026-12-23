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

//! Walk a dying address space PML4[0..256] (user half) and free
//! every leaf frame plus every PDPT/PD/PT subtable allocated under
//! it. PML4[256..511] entries point at PDPTs shared by all live
//! address spaces (seeded once from KERNEL_ASID); they are not
//! touched here.

use super::leaf_release::{leaf, release};
use crate::memory::addr::PhysAddr;
use crate::memory::frame_alloc;
use crate::memory::layout::DIRECTMAP_BASE;
use crate::memory::paging::constants::{
    pte_address, pte_is_huge, pte_is_present, PAGE_TABLE_ENTRIES,
};
use crate::memory::paging::entry_store::store;
use crate::memory::paging::table_frames;

const KERNEL_HALF_START: usize = PAGE_TABLE_ENTRIES / 2;

const _: () = assert!(
    KERNEL_HALF_START == 256,
    "PML4[0..256] is the user half; cleanup must never iterate past 256",
);

fn table_at(phys: u64) -> *mut [u64; PAGE_TABLE_ENTRIES] {
    (DIRECTMAP_BASE + phys) as *mut [u64; PAGE_TABLE_ENTRIES]
}

/// Free every table and leaf frame below `table_phys`, a table at `level`
/// covering the addresses from `base_va`. `keep` is sorted: leaf frames
/// another process still uses (shared surface frames), left allocated for
/// their other holder to free.
///
/// # Safety
///
/// `table_phys` is a 4 KiB page-table page this manager allocated, at
/// `level`, reachable from no root any cpu runs (`teardown_user_half` runs
/// after the address space is switched away from everywhere), so nothing
/// else reads or writes the tables freed here.
unsafe fn free_subtree(table_phys: u64, level: u8, keep: &[PhysAddr], base_va: u64) {
    // SAFETY: by the contract a table of this manager that no one else
    // reads or writes, reached through the directmap.
    let table = unsafe { &mut *table_at(table_phys) };
    // Bytes one entry spans at this level: 4 KiB, 2 MiB, 1 GiB, 512 GiB.
    let span = 1u64 << (12 + 9 * (level as u64 - 1));
    for (i, entry) in table.iter_mut().enumerate() {
        let value = *entry;
        if !pte_is_present(value) {
            continue;
        }
        let va = base_va + i as u64 * span;
        let next_phys = pte_address(value);
        if level == 1 || pte_is_huge(value) {
            // The clock page is every capsule and no its to free.
            let kept = level == 1
                && (keep.binary_search_by_key(&next_phys, |f| f.as_u64()).is_ok()
                    || crate::sys::clock::page::is_frame(next_phys));
            // A device register page or DMA buffer is that of the broker: it scrubs
            // and frees those itself when it releases the grant, on whichever
            // CPU handled the exit. Freed here as well, a DMA frame was put on
            // the RAM free list twice and a register page was zeroed through
            // the directmap, while other drivers' rings already lived there.
            let device = crate::hardware::broker::touches_device_window(va, span);
            let frame = (DIRECTMAP_BASE + next_phys) as *mut u8;
            release(
                leaf(kept, device),
                // SAFETY: release runs this only for a frame of RAM this space
                // alone held (leaf: not kept, not a device window), reached
                // through the directmap, before the frame is freed.
                || unsafe { crate::security::secure_zero(frame, span as usize) },
                || _ = frame_alloc::deallocate_frame(PhysAddr::new(next_phys)),
            );
        } else {
            // SAFETY: a present non-block entry names the next table of the
            // same unreachable space, at the next level down.
            unsafe { free_subtree(next_phys, level - 1, keep, va) };
            table_frames::give(PhysAddr::new(next_phys));
        }
        store(entry, 0);
    }
}

/// Free the user half under the root `cr3_value`: every table and leaf
/// frame below its lower 256 entries, except the leaf frames in `keep`.
///
/// # Safety
///
/// `cr3_value` is a root this manager allocated, already taken out of its
/// table (`take_address_space`), and no cpu runs on it: so no walker and no
/// hardware walk reads or writes any table below it while this frees them.
pub(super) unsafe fn teardown_user_half(cr3_value: PhysAddr, keep: &[PhysAddr]) {
    // SAFETY: by this function contract the root and every table below
    // it are this caller alone, each a 4 KiB table at the level passed,
    // which is `free_subtree` contract; reached through the directmap.
    unsafe {
        let pml4 = &mut *table_at(cr3_value.as_u64());
        for i in 0..KERNEL_HALF_START {
            let value = pml4[i];
            if !pte_is_present(value) {
                continue;
            }
            let pdpt_phys = pte_address(value);
            free_subtree(pdpt_phys, 3, keep, i as u64 * (1u64 << 39));
            table_frames::give(PhysAddr::new(pdpt_phys));
            store(&mut pml4[i], 0);
        }
    }
}
