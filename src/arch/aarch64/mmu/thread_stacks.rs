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

//! Thread kernel stacks in the stack window (stack_window.rs). Each takes a
//! slot past the CPU stacks' tables, the same 64 KiB aligned slot with the
//! same 32 KiB mapped in its lower half, so the stack of a thread runs off its
//! bottom into unmapped space and the bit test of the exception entry catches it
//! as it does those of a CPU. Its pages are frames of their own, zeroed before they
//! are mapped and after they are unmapped, and the level 3 tables under the
//! slots come from frames as slots first need them and stay for reuse.

use spin::Mutex;

use super::geometry::{BLOCK_2M, ENTRIES};
use super::stack_window::{self, STACK_SIZE, STACK_SLOT, STACK_WINDOW};
use super::state::PageTable;
use super::{pointer, tlb, PageAttributes};
use crate::memory::addr::PhysAddr;
use crate::memory::frame_alloc::{allocate_frame, deallocate_frame};

const PAGE_4K: u64 = 4096;
const PAGES: usize = (STACK_SIZE / PAGE_4K) as usize;
/// The first window offset the table of no CPU stack covers.
const FIRST_OFFSET: u64 = stack_window::CPU_L3_TABLES as u64 * BLOCK_2M;
/// The window one level 2 table spans 1 GiB of it.
const L2_SPAN: u64 = ENTRIES as u64 * BLOCK_2M;
pub const THREAD_SLOTS: usize = ((L2_SPAN - FIRST_OFFSET) / STACK_SLOT) as usize;

const _: () = assert!(FIRST_OFFSET % STACK_SLOT == 0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadStackError {
    /// The window was never built.
    NoWindow,
    /// Every thread slot is taken.
    NoSlot,
    /// The frame allocator had no frame, or one outside the direct map.
    NoFrame,
    /// The top handed back is not one this file handed out.
    NotOurs,
}

impl ThreadStackError {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoWindow => "no stack window",
            Self::NoSlot => "no free thread stack slot",
            Self::NoFrame => "no frame for a thread stack",
            Self::NotOurs => "not a thread stack in the window",
        }
    }
}

struct Slots {
    used: [u64; THREAD_SLOTS.div_ceil(64)],
    next: usize,
}

impl Slots {
    fn is_used(&self, slot: usize) -> bool {
        self.used[slot / 64] & (1 << (slot % 64)) != 0
    }

    fn set(&mut self, slot: usize, used: bool) {
        let bit = 1 << (slot % 64);
        if used {
            self.used[slot / 64] |= bit;
        } else {
            self.used[slot / 64] &= !bit;
        }
    }

    fn take(&mut self) -> Option<usize> {
        let slot = (0..THREAD_SLOTS).map(|i| (self.next + i) % THREAD_SLOTS).find(|&s| !self.is_used(s))?;
        self.next = (slot + 1) % THREAD_SLOTS;
        Some(slot)
    }
}

/// Every edit of the thread slots' tables happens under this lock.
static SLOTS: Mutex<Slots> = Mutex::new(Slots { used: [0; THREAD_SLOTS.div_ceil(64)], next: 0 });

fn slot_base(slot: usize) -> u64 {
    STACK_WINDOW + FIRST_OFFSET + slot as u64 * STACK_SLOT
}

/// The address of the direct map for the page at `pa`, if the direct map
/// reaches it. Thread stacks are made only with the MMU on.
fn direct(pa: u64) -> Option<*mut u8> {
    pointer::ram_span(pa, PAGE_4K)
}

/// A zeroed frame, by physical address.
fn zeroed_frame() -> Result<u64, ThreadStackError> {
    let pa = allocate_frame().ok_or(ThreadStackError::NoFrame)?.as_u64();
    let Some(va) = direct(pa) else {
        let _ = deallocate_frame(PhysAddr::new(pa));
        return Err(ThreadStackError::NoFrame);
    };
    // SAFETY: a frame the allocator just handed out, those of nothing else, reached
    // through the direct map, which maps it writable.
    unsafe { core::ptr::write_bytes(va, 0, PAGE_4K as usize) };
    Ok(pa)
}

/// The level 3 table under window offset `offset`, made from a frame if the
/// level 2 entry is empty. Under SLOTS.
fn l3_for(offset: u64) -> Result<&'static mut PageTable, ThreadStackError> {
    let index = (offset / BLOCK_2M) as usize;
    // SAFETY: the window level 2, edited only under SLOTS past the CPU
    // stacks' entries, which this offset is.
    let l2 = unsafe { stack_window::l2() };
    let pa = match l2.table_address(index) {
        Some(pa) => pa,
        None => {
            let pa = zeroed_frame()?;
            // The zeroed table is visible to the walker before the entry
            // that points at it.
            // SAFETY: DSB ISHST only waits for earlier stores; it writes nothing.
            unsafe { core::arch::asm!("dsb ishst", options(nostack, preserves_flags)) };
            l2.set_table(index, pa);
            pa
        }
    };
    let va = direct(pa).ok_or(ThreadStackError::NoFrame)?;
    // SAFETY: a level 3 table this file made from a frame of its own, page
    // aligned, reached through the direct map; edited only under SLOTS.
    Ok(unsafe { &mut *(va as *mut PageTable) })
}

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

/// How many thread slots are taken.
pub fn thread_stacks_in_use() -> usize {
    SLOTS.lock().used.iter().map(|w| w.count_ones() as usize).sum()
}
