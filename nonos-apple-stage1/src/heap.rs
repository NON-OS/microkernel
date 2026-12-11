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

//! The memory the kernel checks of the stage allocate from: one arena, handed
//! out first fit from a list of free blocks kept in address order, each
//! freed block merged with the free blocks either side of it, so the arena
//! comes back whole once everything is freed.
//!
//! Blocks are multiples of 16 bytes on 16-byte boundaries. A free block
//! holds its own size and the address of the next free block in its first 16
//! bytes; an allocated one holds nothing extra, since the caller layout
//! gives its size back on free. Alignment past 16 is met by splitting the
//! front of a free block off as a free block of its own. Only one core
//! ever allocates (the others are parked before the arena exists), so
//! nothing here locks.

use core::alloc::Layout;
use core::ptr::null_mut;

pub use crate::heap_place::place;

/// Every block size and address are multiples of this.
pub const GRAIN: usize = 16;

#[repr(C)]
pub(crate) struct Free {
    pub(crate) size: usize,
    pub(crate) next: *mut Free,
}

/// An arena and the free blocks in it.
pub struct Heap {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) head: *mut Free,
    pub(crate) used: usize,
    pub(crate) peak: usize,
}

pub(crate) const fn round_up(v: usize, to: usize) -> Option<usize> {
    match v.checked_add(to - 1) {
        Some(x) => Some(x & !(to - 1)),
        None => None,
    }
}

/// The size of the block a request of `layout` takes.
pub(crate) fn block_size(layout: Layout) -> Option<usize> {
    round_up(layout.size().max(GRAIN), GRAIN)
}

impl Heap {
    /// An arena of nothing; every allocation fails.
    pub const fn empty() -> Self {
        Self { start: 0, end: 0, head: null_mut(), used: 0, peak: 0 }
    }

    /// The arena `[base, base + len)`, trimmed inward to whole grains.
    ///
    /// # Safety
    /// The range is memory nothing else reads or writes for as long as this
    /// heap or anything allocated from it is in use.
    pub unsafe fn new(base: usize, len: usize) -> Self {
        let Some(start) = round_up(base, GRAIN) else { return Self::empty() };
        let end = base.saturating_add(len) & !(GRAIN - 1);
        if end <= start {
            return Self::empty();
        }
        let head = start as *mut Free;
        // SAFETY: the caller hands over [base, base + len), which holds
        // [start, end), aligned for a Free and at least GRAIN long.
        unsafe { head.write(Free { size: end - start, next: null_mut() }) };
        Self { start, end, head, used: 0, peak: 0 }
    }

    /// Bytes allocated now, in whole blocks.
    #[allow(dead_code)] // for the host tests
    pub fn used(&self) -> usize {
        self.used
    }

    /// The most ever allocated at once.
    pub fn peak(&self) -> usize {
        self.peak
    }

    /// The size of the arena.
    #[allow(dead_code)] // for the host tests
    pub fn capacity(&self) -> usize {
        self.end - self.start
    }

    /// The free blocks, as (address, size), in order.
    #[allow(dead_code)] // for the host tests
    pub fn free_blocks(&self, out: &mut [(usize, usize)]) -> usize {
        let mut n = 0;
        let mut cur = self.head;
        while !cur.is_null() && n < out.len() {
            // SAFETY: a node on the list.
            unsafe {
                out[n] = (cur as usize, (*cur).size);
                cur = (*cur).next;
            }
            n += 1;
        }
        n
    }
}
