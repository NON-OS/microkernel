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

//! An allocator that clears a block before returning it to the free list.
//!
//! A Drop on the owning type covers the original secret, not the copies a
//! clone, an encode buffer or a Vec growth leave behind. Those reach dealloc
//! as ordinary bytes, and a plain free list only overwrites its own links at
//! the head of the block. Wiping on free bounds exposure to the drop rather
//! than to whenever that memory is reused, which may be never. Costs a write
//! per freed word, on every free, since the allocator cannot tell which blocks
//! held secrets.

use core::{alloc::GlobalAlloc, alloc::Layout, ptr};

use super::regions::Regions;

pub struct ZeroOnFree {
    inner: Regions,
    small: super::classes::Classes,
}

impl ZeroOnFree {
    pub const fn empty() -> Self {
        Self { inner: Regions::new(), small: super::classes::Classes::new() }
    }

    /// Hand the first region to the inner allocator.
    ///
    /// # Safety
    /// `base` must point at `bytes` of memory that is writable, unaliased, and
    /// lives as long as the allocator, which is the whole run; once only.
    pub unsafe fn init(&self, base: *mut u8, bytes: usize) {
        // SAFETY: the caller guarantees the region and that no add runs beside.
        unsafe { self.inner.add(base, bytes) };
    }

    /// The regions, for growth to add to.
    pub fn regions(&self) -> &Regions {
        &self.inner
    }
}

// SAFETY: every method forwards to `Regions`, which is itself a sound
// `GlobalAlloc`. `dealloc` writes only within the block the caller is giving
// up, using the layout it was allocated with, and does so before the block
// re-enters the free list, so no live allocation is touched.
unsafe impl GlobalAlloc for ZeroOnFree {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwarded, a small block kept by size; on no room the heap grows
        // and the request is made again. Each round either grew the heap (at
        // most to its cap) or waited on a thread that did; the first refusal ends it.
        let mut block = unsafe { self.small.alloc(&self.inner, layout) };
        while block.is_null() && super::growth::for_layout(&self.inner, layout) {
            // SAFETY: as above, the same request after the heap grew.
            block = unsafe { self.small.alloc(&self.inner, layout) };
        }
        super::stats::took(block, layout.size())
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        if !block.is_null() {
            // SAFETY: the caller states the block is `layout.size()` bytes it
            // owns and is releasing, so every byte is in bounds and unaliased.
            unsafe { wipe(block, layout.size()) };
            super::stats::gave(layout.size());
        }
        // SAFETY: forwarded after the block was cleared in place, a small one kept.
        unsafe { self.small.free(&self.inner, block, layout) }
        // A large block freed may end a peak: whole free pages past what
        // the heap keeps go back to the kernel (park.rs).
        if layout.size() >= super::park::RUN {
            super::growth::trim(&self.inner);
        }
    }
}

/// Zero over the `len` bytes at `block`, each store volatile because the
/// block is dead as far as the compiler is concerned: a plain `write_bytes`
/// is a store to memory nothing reads again, which it is free to drop. Bytes
/// up to the first 8-byte boundary and after the last whole word, words in
/// between, so every byte is written and a large frame buffer takes an
/// eighth of the stores a byte loop does.
///
/// # Safety
/// `block` must be valid for writes of `len` bytes, none of them part of a
/// live allocation.
pub(crate) unsafe fn wipe(block: *mut u8, len: usize) {
    let head = block.align_offset(8).min(len);
    let words = (len - head) / 8;
    let tail = head + words * 8;
    for i in (0..head).chain(tail..len) {
        // SAFETY: `i < len`, inside the block the caller vouches for.
        unsafe { ptr::write_volatile(block.add(i), 0) };
    }
    // SAFETY: `block + head` is 8-aligned (align_offset), and its `words`
    // words end at `block + tail <= block + len`, inside the block.
    let at = unsafe { block.add(head) }.cast::<u64>();
    for i in 0..words {
        // SAFETY: `i < words`, so the word is inside the block and aligned.
        unsafe { ptr::write_volatile(at.add(i), 0) };
    }
}
