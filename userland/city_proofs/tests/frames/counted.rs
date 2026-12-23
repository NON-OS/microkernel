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
//! The heap a test thread holds: every allocation this binary makes goes
//! through the system allocator and is counted on the thread that made it,
//! so a test reads what its own frames keep, whatever runs beside it, and
//! the most they held at once, and the largest single blocks they asked for.
//! A test may cap what its thread holds, to run the City on a short heap.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counted;

thread_local! {
    static RECORDING: Cell<bool> = const { Cell::new(false) };
    static EVENTS: std::cell::RefCell<Vec<(u8, usize, usize, usize)>> = const { std::cell::RefCell::new(Vec::new()) };
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(0) };
    static LARGEST: Cell<usize> = const { Cell::new(0) };
    static LARGE: Cell<usize> = const { Cell::new(0) };
    /// The most this thread may hold, when capped: a block past it is refused.
    static CAP: Cell<Option<isize>> = const { Cell::new(None) };
}

/// Whether a block that grows this thread by `by` would go past its cap.
fn over_cap(by: isize) -> bool {
    let live = LIVE.try_with(Cell::get).unwrap_or(0);
    CAP.try_with(Cell::get).ok().flatten().is_some_and(|cap| live + by > cap)
}

/// From now, refuse any block that would take this thread more than
/// `bytes` past what it holds now, as a heap that cannot grow refuses one;
/// None lifts the cap.
pub fn cap_from_now(bytes: Option<usize>) {
    CAP.with(|c| c.set(bytes.map(|b| live() + b as isize)));
}

/// A block at least this large is counted as a large one.
pub const LARGE_BLOCK: usize = 1 << 20;

/// A block of `size` asked for: the largest, and the large ones, counted.
fn asked(size: usize) {
    let _ = LARGEST.try_with(|l| l.set(l.get().max(size)));
    if size >= LARGE_BLOCK {
        let _ = LARGE.try_with(|l| l.set(l.get() + 1));
    }
}

fn count(by: isize) {
    let _ = LIVE.try_with(|l| {
        l.set(l.get() + by);
        let _ = PEAK.try_with(|p| p.set(p.get().max(l.get())));
    });
}

// SAFETY: every call is passed straight to `System` with the caller
// pointer and layout, so `Counted` keeps every contract `System` keeps; the
// count it adds is a thread-local integer and never touches the memory.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if over_cap(l.size() as isize) {
            return std::ptr::null_mut();
        }
        count(l.size() as isize);
        asked(l.size());
        // SAFETY: `l` is the layout of the caller, nonzero in size as `alloc` requires.
        let p = unsafe { System.alloc(l) };
        note((0, l.size(), p as usize, 0));
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        count(-(l.size() as isize));
        note((1, l.size(), p as usize, 0));
        // SAFETY: `p` came from `System` through `alloc` or `realloc` here with `l`.
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        if over_cap(size as isize - l.size() as isize) {
            return std::ptr::null_mut();
        }
        count(size as isize - l.size() as isize);
        asked(size);
        // SAFETY: `p` came from `System` with `l`; `size` is the caller, nonzero.
        let q = unsafe { System.realloc(p, l, size) };
        note((2, size, p as usize, q as usize));
        q
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

/// The bytes this thread holds now.
pub fn live() -> isize {
    LIVE.with(Cell::get)
}

/// The most this thread has held since `from_now` was last called.
pub fn peak() -> isize {
    PEAK.with(Cell::get)
}

/// The largest block asked for, and how many of LARGE_BLOCK or more, since
/// `from_now` was last called.
pub fn blocks() -> (usize, usize) {
    (LARGEST.with(Cell::get), LARGE.with(Cell::get))
}

/// Start the high-water mark and the block counts again from now.
pub fn from_now() {
    PEAK.with(|p| p.set(live()));
    LARGEST.with(|l| l.set(0));
    LARGE.with(|l| l.set(0));
}

/// Record each alloc (0, size, block), free (1, size, block) and realloc
/// (2, new size, old block, new block) this thread makes while `on`.
pub fn record(on: bool) -> Vec<(u8, usize, usize, usize)> {
    RECORDING.with(|r| r.set(on));
    EVENTS.with(|e| core::mem::take(&mut *e.borrow_mut()))
}

fn note(ev: (u8, usize, usize, usize)) {
    if RECORDING.try_with(Cell::get).unwrap_or(false) {
        RECORDING.with(|r| r.set(false));
        EVENTS.with(|e| e.borrow_mut().push(ev));
        RECORDING.with(|r| r.set(true));
    }
}
