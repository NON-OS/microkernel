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
use core::ptr::{null_mut, NonNull};

/// Every block size and address are multiples of this.
pub const GRAIN: usize = 16;

#[repr(C)]
struct Free {
    size: usize,
    next: *mut Free,
}

/// An arena and the free blocks in it.
pub struct Heap {
    start: usize,
    end: usize,
    head: *mut Free,
    used: usize,
    peak: usize,
}

const fn round_up(v: usize, to: usize) -> Option<usize> {
    match v.checked_add(to - 1) {
        Some(x) => Some(x & !(to - 1)),
        None => None,
    }
}

/// The size of the block a request of `layout` takes.
fn block_size(layout: Layout) -> Option<usize> {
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

/// Where an arena of `len` bytes goes: from `top`, iBoot
/// top_of_kernel_data (the end of what it placed in RAM for its payload),
/// up to a 16 KiB page, as m1n1 places its heap; moved past any range in
/// `avoid` it would overlap; and wholly inside RAM `[ram_base, ram_end)`.
/// `None` when it does not fit.
pub fn place(top: u64, len: u64, ram_base: u64, ram_end: u64, avoid: &[(u64, u64)]) -> Option<u64> {
    const PAGE: u64 = 0x4000;
    let up = |v: u64| v.checked_add(PAGE - 1).map(|x| x & !(PAGE - 1));
    let mut at = up(top.max(ram_base))?;
    // Each move is past the end of a range it overlapped, so at most one
    // per range before it overlaps none.
    for _ in 0..=avoid.len() {
        let end = at.checked_add(len)?;
        match avoid.iter().find(|&&(b, l)| l > 0 && b < end && at < b.saturating_add(l)) {
            Some(&(b, l)) => at = up(b.checked_add(l)?)?,
            None => return (end <= ram_end).then_some(at),
        }
    }
    None
}
