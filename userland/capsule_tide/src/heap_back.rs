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
//! The heap of a class backed the moment it is made. The libc heap maps
//! only its floor at once and the rest as blocks ask for it, so the class
//! Tide chose from the free memory at start holds only if Tide takes that
//! memory then: what it leaves unmapped, other capsules map, and a held
//! model asked for later finds no room. One block of nearly the whole heap,
//! given back at once, maps it as one run, which libc never unmaps.

use alloc::alloc::{alloc, dealloc, Layout};

/// Kept off the block: the floor libc maps at once, the alignment of the
/// block, and the words the free list keeps around it.
const KEEP_OFF: u64 = (8 << 20) + (64 << 10);
const PAGE: usize = 4096;

/// Maps and backs `heap` bytes of heap now; whether it could.
pub fn back(heap: u64) -> bool {
    let Some(size) = heap.checked_sub(KEEP_OFF).and_then(|b| usize::try_from(b).ok()) else {
        return false;
    };
    let Ok(layout) = Layout::from_size_align(size, PAGE) else { return false };
    if layout.size() == 0 {
        return false;
    }
    // SAFETY: the layout is not zero sized; a null answer is checked.
    let p = unsafe { alloc(layout) };
    if p.is_null() {
        return false;
    }
    // A block nothing writes lets the compiler drop the allocation and its
    // free as a pair, and then no memory is mapped: a volatile store is a
    // use it must keep.
    // SAFETY: `p` is a live block of `size` bytes, at least one.
    unsafe { core::ptr::write_volatile(p, 0) };
    // SAFETY: `p` came from `alloc` with `layout` just now and nothing else
    // holds it.
    unsafe { dealloc(p, layout) };
    // The block was never used: the peak the gate reads starts after it.
    nonos_libc::heap_reset_peak();
    true
}
