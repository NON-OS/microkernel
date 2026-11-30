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

//! The sizes the heap keeps freed blocks of (classes.rs), and a list of kept
//! blocks of one size, linked through each block's first word.

use core::alloc::Layout;

/// Sizes 16 to 512 bytes, a power of two each, every block aligned to 16.
pub const SIZES: usize = 6;
const LEAST: usize = 16;
/// The most bytes one size keeps; a block past it goes back to the heap.
pub const KEEP: usize = 64 * 1024;

/// The size kept for `layout`, by index, and the layout its blocks are made
/// with; None for a block too large or too aligned to keep.
pub fn class(layout: Layout) -> Option<(usize, Layout)> {
    let size = layout.size().max(LEAST).next_power_of_two();
    if layout.align() > LEAST || size > LEAST << (SIZES - 1) {
        return None;
    }
    let i = (size.trailing_zeros() - LEAST.trailing_zeros()) as usize;
    Some((i, Layout::from_size_align(size, LEAST).ok()?))
}

/// Kept blocks of one size: the first, and how many.
#[derive(Clone, Copy)]
pub struct List(pub *mut u8, pub usize);

impl List {
    pub const EMPTY: List = List(core::ptr::null_mut(), 0);

    /// The first kept block, taken off the list; null when none is kept.
    ///
    /// # Safety
    /// Every block on the list was put there by `put` and is not otherwise used.
    pub unsafe fn take(&mut self) -> *mut u8 {
        let block = self.0;
        if !block.is_null() {
            // SAFETY: `put` wrote the next block's address in this one's first word.
            self.0 = unsafe { block.cast::<*mut u8>().read() };
            self.1 -= 1;
        }
        block
    }

    /// Keep `block`, of `size` bytes, unless the size holds KEEP bytes already.
    ///
    /// # Safety
    /// `block` is freed by its owner, 16-aligned and at least 16 bytes.
    pub unsafe fn put(&mut self, block: *mut u8, size: usize) -> bool {
        if (self.1 + 1) * size > KEEP {
            return false;
        }
        // SAFETY: the caller gives up the block, aligned and long enough for a word.
        unsafe { block.cast::<*mut u8>().write(self.0) };
        *self = List(block, self.1 + 1);
        true
    }
}
