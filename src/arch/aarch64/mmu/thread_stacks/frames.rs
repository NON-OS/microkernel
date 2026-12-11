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

//! Frames for thread stacks: zeroed before use, reached through the direct
//! map, and the level 3 tables under the slots made from them as needed.

use super::super::geometry::BLOCK_2M;
use super::super::state::PageTable;
use super::super::{pointer, stack_window};
use super::error::ThreadStackError;
use super::slots::PAGE_4K;
use crate::memory::addr::PhysAddr;
use crate::memory::frame_alloc::{allocate_frame, deallocate_frame};

/// The address of the direct map for the page at `pa`, if the direct map
/// reaches it. Thread stacks are made only with the MMU on.
fn direct(pa: u64) -> Option<*mut u8> {
    pointer::ram_span(pa, PAGE_4K)
}

/// A zeroed frame, by physical address.
pub(super) fn zeroed_frame() -> Result<u64, ThreadStackError> {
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
pub(super) fn l3_for(offset: u64) -> Result<&'static mut PageTable, ThreadStackError> {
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
