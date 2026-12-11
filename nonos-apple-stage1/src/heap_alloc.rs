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

//! Handing out and taking back the blocks of the heap: first fit from the free
//! list, and each freed block merged with the free blocks either side.

use core::alloc::Layout;
use core::ptr::{null_mut, NonNull};

use crate::heap::{block_size, round_up, Free, Heap, GRAIN};

impl Heap {
    /// A block for `layout`, or `None` when no free block holds one.
    pub fn alloc(&mut self, layout: Layout) -> Option<NonNull<u8>> {
        let size = block_size(layout)?;
        let align = layout.align().max(GRAIN);
        let mut prev: *mut Free = null_mut();
        let mut cur = self.head;
        while !cur.is_null() {
            // SAFETY: every node on the list is a free block inside the
            // arena, written by this heap and not handed out since.
            let (blk_size, next) = unsafe { ((*cur).size, (*cur).next) };
            let at = cur as usize;
            let fits = round_up(at, align)
                .and_then(|p| p.checked_add(size).map(|e| (p, e)))
                .filter(|&(_, e)| e <= at + blk_size);
            if let Some((p, e)) = fits {
                let front = p - at;
                let back = at + blk_size - e;
                // What takes the place of this block on the list: the front, if
                // alignment left one, then the back, if any is left.
                let mut link = next;
                if back > 0 {
                    let b = e as *mut Free;
                    // SAFETY: [e, at + blk_size) is the tail of the free block,
                    // a whole number of grains, at least one.
                    unsafe { b.write(Free { size: back, next: link }) };
                    link = b;
                }
                if front > 0 {
                    // SAFETY: `cur` stays a free block, cut to its front.
                    unsafe { cur.write(Free { size: front, next: link }) };
                    link = cur;
                }
                if prev.is_null() {
                    self.head = link;
                } else {
                    // SAFETY: `prev` is the free block before `cur`.
                    unsafe { (*prev).next = link };
                }
                self.used += size;
                self.peak = self.peak.max(self.used);
                return NonNull::new(p as *mut u8);
            }
            prev = cur;
            cur = next;
        }
        None
    }

    /// Give back a block `alloc` returned for `layout`.
    ///
    /// # Safety
    /// `ptr` came from this heap `alloc` with the same `layout`, and is
    /// not used again.
    pub unsafe fn dealloc(&mut self, ptr: NonNull<u8>, layout: Layout) {
        let Some(size) = block_size(layout) else { return };
        let at = ptr.as_ptr() as usize;
        debug_assert!(at >= self.start && at + size <= self.end && at.is_multiple_of(GRAIN));
        // The free blocks either side of `at`.
        let mut prev: *mut Free = null_mut();
        let mut next = self.head;
        while !next.is_null() && (next as usize) < at {
            prev = next;
            // SAFETY: a node on the list.
            next = unsafe { (*next).next };
        }
        let node = at as *mut Free;
        // SAFETY: the block is the caller to give back, whole grains.
        unsafe { node.write(Free { size, next }) };
        // Merge with the next free block when they touch.
        if !next.is_null() && at + size == next as usize {
            // SAFETY: both are free blocks; `next` is absorbed into `node`.
            unsafe {
                (*node).size += (*next).size;
                (*node).next = (*next).next;
            }
        }
        // And with the previous one.
        // SAFETY: read only when `prev` is a node on the list.
        let prev_end = if prev.is_null() { 0 } else { prev as usize + unsafe { (*prev).size } };
        if !prev.is_null() && prev_end == at {
            // SAFETY: both are free blocks; `node` is absorbed into `prev`.
            unsafe {
                (*prev).size += (*node).size;
                (*prev).next = (*node).next;
            }
        } else if prev.is_null() {
            self.head = node;
        } else {
            // SAFETY: `prev` is the free block before `node`.
            unsafe { (*prev).next = node };
        }
        self.used -= size;
    }
}
