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
//! `Kept` as the allocator of the process: large blocks through its shelf,
//! everything else straight to those of the system.

use super::kept::{Kept, LARGE};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    /// The largest block this thread is given; none larger, as a heap held to
    /// its class has no room for it. Unlimited unless a test sets it.
    static LIMIT: Cell<usize> = const { Cell::new(usize::MAX) };
}

fn refused(size: usize) -> bool {
    LIMIT.try_with(Cell::get).is_ok_and(|most| size > most)
}

/// Runs `f` with no block larger than `bytes` given on this thread, as a
/// heap with no room for a larger one: what a request asks of it is then
/// refused, never ends the process, if it is asked with a call that can fail.
pub fn refusing<T>(bytes: usize, f: impl FnOnce() -> T) -> T {
    LIMIT.with(|l| l.set(bytes));
    let out = f();
    LIMIT.with(|l| l.set(usize::MAX));
    out
}

// SAFETY: every block handed out came from `System` with the same size and
// alignment the caller asks for, and each is on the shelf or with one
// caller, never both.
unsafe impl GlobalAlloc for Kept {
    /// A kept block of `l` size and alignment, else a new one.
    ///
    /// # Safety
    ///
    /// `GlobalAlloc` contract for this method.
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if refused(l.size()) {
            return core::ptr::null_mut();
        }
        let kept = if l.size() >= LARGE { self.take(l) } else { None };
        // SAFETY: `l` is the caller layout, of non-zero size per the contract of this trait.
        kept.unwrap_or_else(|| unsafe { System.alloc(l) })
    }

    /// As `alloc`, every byte zero.
    ///
    /// # Safety
    ///
    /// `GlobalAlloc` contract for this method.
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        if refused(l.size()) {
            return core::ptr::null_mut();
        }
        if l.size() >= LARGE {
            if let Some(p) = self.take(l) {
                // SAFETY: `p` is a block of `l.size()` bytes that no one else holds.
                unsafe { core::ptr::write_bytes(p, 0, l.size()) };
                return p;
            }
        }
        // SAFETY: `l` is the caller layout, of non-zero size per the contract of this trait.
        unsafe { System.alloc_zeroed(l) }
    }

    /// Shelves `p` when it is large and there is room, else frees it.
    ///
    /// # Safety
    ///
    /// `GlobalAlloc` contract for this method.
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if l.size() < LARGE || !self.keep(p, l) {
            // SAFETY: `p` came from `System` (directly or off the shelf) with layout `l`.
            unsafe { System.dealloc(p, l) }
        }
    }

    /// The system for small blocks; large ones move through the shelf.
    ///
    /// # Safety
    ///
    /// `GlobalAlloc` contract for this method.
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        if refused(size) {
            return core::ptr::null_mut();
        }
        if l.size() < LARGE && size < LARGE {
            // SAFETY: `p` came from `System` with layout `l`; the caller
            // keeps the contract of this trait for `size`.
            return unsafe { System.realloc(p, l, size) };
        }
        let Ok(new) = Layout::from_size_align(size, l.align()) else {
            return core::ptr::null_mut();
        };
        // SAFETY: `new` has the caller non-zero size and valid alignment.
        let q = unsafe { self.alloc(new) };
        if !q.is_null() {
            // SAFETY: both blocks hold at least the smaller size and are
            // distinct; `p` is the caller and is freed with its layout.
            unsafe {
                core::ptr::copy_nonoverlapping(p, q, l.size().min(size));
                self.dealloc(p, l);
            }
        }
        q
    }
}
