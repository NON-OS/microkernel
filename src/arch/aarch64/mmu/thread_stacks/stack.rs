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

//! Making and freeing one thread stack: its frames mapped into a free slot,
//! and on free unmapped, dropped from the TLB of every CPU and given back.

use super::super::geometry::ENTRIES;
use super::super::stack_window::{self, STACK_SIZE, STACK_SLOT, STACK_WINDOW};
use super::super::{tlb, PageAttributes};
use super::error::ThreadStackError;
use super::frames::{l3_for, zeroed_frame};
use super::slots::{slot_base, FIRST_OFFSET, PAGES, PAGE_4K, SLOTS, THREAD_SLOTS};
use crate::memory::addr::PhysAddr;
use crate::memory::frame_alloc::deallocate_frame;

/// Map a fresh 32 KiB stack into a free thread slot and return its top.
pub fn alloc_thread_stack() -> Result<u64, ThreadStackError> {
    if !stack_window::built() {
        return Err(ThreadStackError::NoWindow);
    }
    let mut slots = SLOTS.lock();
    let slot = slots.take().ok_or(ThreadStackError::NoSlot)?;
    let base = slot_base(slot);
    let offset = base - STACK_WINDOW;
    let l3 = l3_for(offset)?;
    let first = ((offset / PAGE_4K) % ENTRIES as u64) as usize;
    let attrs = PageAttributes::kernel_data();
    let mut frames = [0u64; PAGES];
    for page in 0..PAGES {
        match zeroed_frame() {
            Ok(pa) => frames[page] = pa,
            Err(e) => {
                for pa in &frames[..page] {
                    let _ = deallocate_frame(PhysAddr::new(*pa));
                }
                return Err(e);
            }
        }
    }
    for (page, pa) in frames.iter().enumerate() {
        l3.set_page(first + page, *pa, &attrs);
    }
    // The stack zeroed pages and their entries are visible before anything
    // runs on it. The entries were empty, so no TLB holds them.
    // SAFETY: DSB ISHST and ISB only wait for stores and resynchronize the
    // instruction stream; they write nothing.
    unsafe { core::arch::asm!("dsb ishst", "isb", options(nostack, preserves_flags)) };
    slots.set(slot, true);
    Ok(base + STACK_SIZE)
}

/// Unmap the thread stack whose top is `top`, drop it from the TLB of every CPU,
/// and give its frames back zeroed. The caller is not running on it.
pub fn free_thread_stack(top: u64) -> Result<(), ThreadStackError> {
    let base = top.checked_sub(STACK_SIZE).ok_or(ThreadStackError::NotOurs)?;
    let offset = base.checked_sub(STACK_WINDOW + FIRST_OFFSET).ok_or(ThreadStackError::NotOurs)?;
    if offset % STACK_SLOT != 0 || offset / STACK_SLOT >= THREAD_SLOTS as u64 {
        return Err(ThreadStackError::NotOurs);
    }
    let slot = (offset / STACK_SLOT) as usize;
    let mut slots = SLOTS.lock();
    if !slots.is_used(slot) {
        return Err(ThreadStackError::NotOurs);
    }
    let l3 = l3_for(base - STACK_WINDOW)?;
    let first = (((base - STACK_WINDOW) / PAGE_4K) % ENTRIES as u64) as usize;
    let mut frames = [0u64; PAGES];
    for (page, frame) in frames.iter_mut().enumerate() {
        *frame = l3.page_address(first + page).unwrap_or(0);
        l3.clear_entry(first + page);
    }
    for page in 0..PAGES {
        // dsb ishst, tlbi vaae1is, dsb ish, isb: no CPU translates it after.
        tlb::flush_tlb_page(base + page as u64 * PAGE_4K);
    }
    for pa in frames.into_iter().filter(|&pa| pa != 0) {
        // deallocate_frame zeroes the frame before the allocator takes it.
        let _ = deallocate_frame(PhysAddr::new(pa));
    }
    slots.set(slot, false);
    Ok(())
}
