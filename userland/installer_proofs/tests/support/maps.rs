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
//! Host stand-ins for the fresh mappings of `nonos_libc`: `mmap_fresh` and
//! `mk_munmap`, over the system allocator and outside the heap the watch
//! counts (`alloc_watch.rs`), each mapping recorded so a test sees it made and
//! unmapped.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;

thread_local! {
    static LIVE: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) };
    static MADE: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

/// `len` zeroed bytes, page aligned, as the kernel maps them.
///
/// # Errors
///
/// EINVAL for an empty or unaligned length, ENOMEM when the host has none.
pub fn mmap_fresh(len: usize, _prot: u32) -> Result<*mut u8, i64> {
    let layout = Layout::from_size_align(len, 4096).map_err(|_| -22)?;
    if len == 0 || !len.is_multiple_of(4096) {
        return Err(-22);
    }
    // SAFETY: a layout of non-zero size.
    let p = unsafe { System.alloc_zeroed(layout) };
    if p.is_null() {
        return Err(-12);
    }
    LIVE.with(|l| l.borrow_mut().push((p as usize, len)));
    MADE.with(|m| m.borrow_mut().push(len));
    Ok(p)
}

/// Unmap a mapping `mmap_fresh` made, whole; EINVAL for any other range.
/// The block freed is the one the record holds, never the pointer passed.
pub fn mk_munmap(addr: *mut u8, len: usize) -> i64 {
    let at = LIVE.with(|l| l.borrow().iter().position(|&m| m == (addr as usize, len)));
    let Some(at) = at else { return -22 };
    let (block, len) = LIVE.with(|l| l.borrow_mut().remove(at));
    // SAFETY: the block `mmap_fresh` allocated with this very layout, freed
    // once: its record is gone with this call.
    unsafe { System.dealloc(block as *mut u8, Layout::from_size_align_unchecked(len, 4096)) };
    0
}

/// The lengths of the mappings still mapped.
#[must_use]
pub fn live() -> Vec<usize> {
    LIVE.with(|l| l.borrow().iter().map(|&(_, len)| len).collect())
}

/// The lengths of every mapping made since the last `reset`.
#[must_use]
pub fn made() -> Vec<usize> {
    MADE.with(|m| m.borrow().clone())
}

pub fn reset() {
    MADE.with(|m| m.borrow_mut().clear());
}
