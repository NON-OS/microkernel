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

//! What the heap holds: bytes in live blocks now, the most it has held, the
//! most it may grow to, and what is mapped of that now. Atomics the allocator
//! bumps on each alloc and free, so a capsule can say how close an operation
//! came to its ceiling.

use core::sync::atomic::{AtomicUsize, Ordering};

static USED: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static SIZE: AtomicUsize = AtomicUsize::new(0);
static MAPPED: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stats {
    pub used: usize,
    pub peak: usize,
    /// The ceiling of the heap: what init was asked for, raised by `grow`. Room
    /// for a block is `size - used`; the heap maps more as blocks need it.
    pub size: usize,
    /// What is mapped of `size` now.
    pub mapped: usize,
}

pub fn stats() -> Stats {
    let o = Ordering::Relaxed;
    Stats { used: USED.load(o), peak: PEAK.load(o), size: SIZE.load(o), mapped: MAPPED.load(o) }
}

/// Start a new peak from what is held now, so the peak of one operation can be
/// read on its own.
pub fn reset_peak() {
    PEAK.store(USED.load(Ordering::Relaxed), Ordering::Relaxed);
}

pub(super) fn sized(cap: usize, mapped: usize) {
    SIZE.store(cap, Ordering::Relaxed);
    MAPPED.store(mapped, Ordering::Relaxed);
}

/// `bytes` more mapped, within the ceiling.
pub(super) fn grew(bytes: usize) {
    MAPPED.fetch_add(bytes, Ordering::Relaxed);
}

/// `bytes` given back to the kernel (park.rs).
pub(super) fn gave_back(bytes: usize) {
    MAPPED.fetch_sub(bytes, Ordering::Relaxed);
}

/// The ceiling raised by `bytes`, all of them mapped (`grow`).
pub(super) fn raised(bytes: usize) {
    SIZE.fetch_add(bytes, Ordering::Relaxed);
    grew(bytes);
}

/// `block` as the allocator gave it, counted when it is one.
pub(super) fn took(block: *mut u8, bytes: usize) -> *mut u8 {
    if !block.is_null() {
        let now = USED.fetch_add(bytes, Ordering::Relaxed) + bytes;
        PEAK.fetch_max(now, Ordering::Relaxed);
    }
    block
}

pub(super) fn gave(bytes: usize) {
    USED.fetch_sub(bytes, Ordering::Relaxed);
}
