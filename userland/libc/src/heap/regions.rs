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

//! The regions of the heap: up to MAX mapped ranges, each a first-fit heap. A block
//! comes from the first with room and goes back to the one whose range holds
//! it; a range starting at the end of the last one extends it. Regions are never
//! removed, and one is published (bounds, then count) only once it is ready.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr;
use core::sync::atomic::{AtomicUsize, Ordering};

use linked_list_allocator::LockedHeap;

/// The most regions a heap holds.
pub const MAX: usize = 32;

pub struct Regions {
    pub(super) heaps: [LockedHeap; MAX],
    start: [AtomicUsize; MAX],
    end: [AtomicUsize; MAX],
    pub(super) count: AtomicUsize,
}

impl Default for Regions {
    fn default() -> Self {
        Self::new()
    }
}

impl Regions {
    pub const fn new() -> Self {
        Self {
            heaps: [const { LockedHeap::empty() }; MAX],
            start: [const { AtomicUsize::new(0) }; MAX],
            end: [const { AtomicUsize::new(0) }; MAX],
            count: AtomicUsize::new(0),
        }
    }

    /// How many region slots are taken.
    pub fn count(&self) -> usize {
        self.count.load(Ordering::Acquire)
    }

    /// Whether a range that does not meet the last region has no slot left.
    pub fn full(&self) -> bool {
        self.count() == MAX
    }

    /// Take `bytes` at `base` into the heap: the last region grows when the
    /// range begins at its end, else the range is a region of its own. False,
    /// with nothing taken, when it needs a slot and none is left.
    ///
    /// # Safety
    /// `bytes` at `base` must be writable, unaliased memory of this process
    /// for the whole run, and no other `add` may run at the same time.
    pub unsafe fn add(&self, base: *mut u8, bytes: usize) -> bool {
        let n = self.count.load(Ordering::Acquire);
        let at = base as usize;
        if n > 0 && self.end[n - 1].load(Ordering::Acquire) == at {
            // Held across the end store, so no block of the new top is out
            // before the bounds of the region cover it.
            let mut heap = self.heaps[n - 1].lock();
            // SAFETY: the range begins at the end of the region, and the caller
            // vouches for it; the heap takes it as its new top.
            unsafe { heap.extend(bytes) };
            self.end[n - 1].store(at + bytes, Ordering::Release);
            drop(heap);
            return true;
        }
        if n == MAX {
            return false;
        }
        // SAFETY: slot n is unpublished, so no block lives in it; the caller vouches for the range.
        unsafe { self.heaps[n].lock().init(base, bytes) };
        self.start[n].store(at, Ordering::Relaxed);
        self.end[n].store(at + bytes, Ordering::Relaxed);
        self.count.store(n + 1, Ordering::Release);
        true
    }

    /// Whether `a` and `b` lie in the same region, the newest that holds
    /// each, so a range from one to the other goes back to one heap.
    pub fn same_region(&self, a: usize, b: usize) -> bool {
        let at = |x: usize| {
            (0..self.count.load(Ordering::Acquire)).rev().find(|&i| {
                self.start[i].load(Ordering::Relaxed) <= x
                    && x < self.end[i].load(Ordering::Acquire)
            })
        };
        let i = at(a);
        i.is_some() && i == at(b)
    }

    fn holding(&self, block: *mut u8) -> Option<&LockedHeap> {
        let at = block as usize;
        // Newest first: a range may lie in pages an older region gave back
        // and lost to another mapping (park.rs), which it never hands out.
        (0..self.count.load(Ordering::Acquire))
            .rev()
            .find(|&i| {
                self.start[i].load(Ordering::Relaxed) <= at
                    && at < self.end[i].load(Ordering::Acquire)
            })
            .map(|i| &self.heaps[i])
    }
}

// SAFETY: each block comes from the LockedHeap of one region, a sound GlobalAlloc,
// and goes back to that same heap, found by the newest range that holds it;
// a range lies in an older one only over pages the older lost for good.
unsafe impl GlobalAlloc for Regions {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        for heap in &self.heaps[..self.count.load(Ordering::Acquire)] {
            // SAFETY: the request of the caller, forwarded unchanged.
            let p = unsafe { heap.alloc(layout) };
            if !p.is_null() {
                return p;
            }
        }
        ptr::null_mut()
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // A block no region holds was never handed out here: nothing to free.
        if let Some(heap) = self.holding(block) {
            // SAFETY: the block lies in the range of this heap, so it came from it,
            // in `layout` as the contract of the caller says.
            unsafe { heap.dealloc(block, layout) }
        }
    }
}
