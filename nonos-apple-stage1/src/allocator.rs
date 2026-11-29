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

//! The stage's global allocator: `heap::Heap` over the arena the stage
//! places once its map is on. Before that, and if no arena fits, every
//! allocation fails, and an allocation failure stops the stage.

use crate::heap::Heap;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr::{null_mut, NonNull};

struct StageHeap(UnsafeCell<Heap>);

// SAFETY: only the booting core runs Rust once the arena exists; the
// others wait in stage1_secondary's assembly, which allocates nothing.
unsafe impl Sync for StageHeap {}

#[global_allocator]
static HEAP: StageHeap = StageHeap(UnsafeCell::new(Heap::empty()));

/// Allocate from `[base, base + len)` from now on.
///
/// # Safety
/// The range is mapped Normal memory nothing else uses while the stage
/// runs, and nothing has been allocated yet.
pub unsafe fn init(base: u64, len: u64) {
    // SAFETY: the caller's range; the booting core alone touches HEAP.
    unsafe { *HEAP.0.get() = Heap::new(base as usize, len as usize) };
}

/// The most the stage has had allocated at once.
pub fn peak() -> usize {
    // SAFETY: the booting core alone touches HEAP.
    unsafe { (*HEAP.0.get()).peak() }
}

unsafe impl GlobalAlloc for StageHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the booting core alone touches the heap, and no
        // allocation is made while another is in progress.
        let heap = unsafe { &mut *self.0.get() };
        heap.alloc(layout).map_or(null_mut(), NonNull::as_ptr)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Some(p) = NonNull::new(ptr) {
            // SAFETY: as in alloc; GlobalAlloc's contract makes `ptr` a
            // block this heap handed out for `layout`.
            unsafe { (*self.0.get()).dealloc(p, layout) };
        }
    }
}
