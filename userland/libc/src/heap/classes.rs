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

//! Small blocks kept by size in front of the linked-list heap, whose first fit
//! walks every hole before the one it takes, a block wiped before it is kept as
//! before it is freed (zero_on_free.rs).

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

use linked_list_allocator::LockedHeap;

use super::size_class::{class, List, SIZES};

pub struct Classes(AtomicBool, UnsafeCell<[List; SIZES]>);

// SAFETY: the lists are touched only inside `with`, holding the flag.
unsafe impl Sync for Classes {}

impl Default for Classes {
    fn default() -> Self {
        Self::new()
    }
}

impl Classes {
    pub const fn new() -> Self {
        Self(AtomicBool::new(false), UnsafeCell::new([List::EMPTY; SIZES]))
    }

    /// A block for `layout`: a kept one of its size, else one from `heap`.
    ///
    /// # Safety
    /// As `GlobalAlloc::alloc`.
    pub unsafe fn alloc(&self, heap: &LockedHeap, layout: Layout) -> *mut u8 {
        // SAFETY: a size no class keeps: the `GlobalAlloc::alloc` request of the caller,
        // passed to `heap` unchanged.
        let Some((i, made)) = class(layout) else { return unsafe { heap.alloc(layout) } };
        // SAFETY: only `free` puts blocks on the lists, each given up by its owner.
        let kept = self.with(|lists| unsafe { lists[i].take() });
        if !kept.is_null() {
            return kept;
        }
        // SAFETY: as the request of the caller, in the layout of the size.
        unsafe { heap.alloc(made) }
    }

    /// Keep `block`, every byte of it already zero, or give it back to `heap`.
    ///
    /// # Safety
    /// As `GlobalAlloc::dealloc`.
    pub unsafe fn free(&self, heap: &LockedHeap, block: *mut u8, layout: Layout) {
        // SAFETY: a size no class keeps, so `block` came from `heap` in this very
        // layout, as the caller `GlobalAlloc::dealloc` contract says.
        let Some((i, made)) = class(layout) else { return unsafe { heap.dealloc(block, layout) } };
        // SAFETY: a block of this size came from `alloc` in the layout of the size.
        if !self.with(|lists| unsafe { lists[i].put(block, made.size()) }) {
            // SAFETY: the list is full; `block` was made by `heap` in the class layout
            // `made`, and goes back to it in that same layout.
            unsafe { heap.dealloc(block, made) }
        }
    }

    fn with<R>(&self, f: impl FnOnce(&mut [List; SIZES]) -> R) -> R {
        while self.0.swap(true, Ordering::Acquire) {
            core::hint::spin_loop();
        }
        // SAFETY: the flag is held, so nothing else touches the lists.
        let r = f(unsafe { &mut *self.1.get() });
        self.0.store(false, Ordering::Release);
        r
    }
}
