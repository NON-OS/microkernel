// NONOS Operating System (AGPL-3.0-or-later)
//! The most heap the calling thread held at once while a closure ran, for
//! tests that bound what a decoder allocates. Every allocation is counted
//! on the thread that makes or frees it, so tests running beside it do not
//! touch the figure.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    /* (live, peak) bytes of this thread. */
    static LIVE: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

fn note(grow: usize, shrink: usize) {
    let _ = LIVE.try_with(|c| {
        let (live, peak) = c.get();
        let live = live.saturating_add(grow).saturating_sub(shrink);
        c.set((live, peak.max(live)));
    });
}

struct Counting;

// SAFETY: every call is passed to System unchanged; the counting only
// reads sizes, so the contract of System is the whole of this one.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note(layout.size(), 0);
        // SAFETY: the `alloc` request of the caller, passed to System unchanged.
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note(layout.size(), 0);
        // SAFETY: the `alloc_zeroed` request of the caller, passed to System
        // unchanged.
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        note(0, layout.size());
        // SAFETY: `p` came from System through this allocator with this layout,
        // as the caller `dealloc` contract says.
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        note(new, layout.size());
        // SAFETY: `p` came from System through this allocator with this layout,
        // and `new` is that of the caller, as `realloc` contract says.
        unsafe { System.realloc(p, layout, new) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The peak of the heap of this thread while `f` ran, above what it held before.
pub fn peak_of(f: impl FnOnce()) -> usize {
    LIVE.with(|c| c.set((0, 0)));
    f();
    LIVE.with(|c| c.get().1)
}
