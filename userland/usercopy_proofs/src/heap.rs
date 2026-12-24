// NONOS Operating System (AGPL-3.0-or-later)
//! A heap that refuses every allocation while the thread that asks has
//! said so, and counts what it refused: so a test can drive a buffer the
//! kernel takes fallibly to its refusal, and see that one it must not take
//! was never asked for.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static REFUSE: Cell<bool> = const { Cell::new(false) };
    static REFUSED: Cell<usize> = const { Cell::new(0) };
}

pub struct Heap;

fn refused() -> bool {
    let on = REFUSE.try_with(Cell::get).unwrap_or(false);
    if on {
        let _ = REFUSED.try_with(|n| n.set(n.get() + 1));
    }
    on
}

// SAFETY: every block comes from the system allocator and goes back to it
// with the layout it was taken with; a refusal hands out no block at all.
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if refused() {
            return core::ptr::null_mut();
        }
        // SAFETY: the layout is the caller's, as GlobalAlloc::alloc takes it.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if refused() {
            return core::ptr::null_mut();
        }
        // SAFETY: the layout is the caller's, as GlobalAlloc::alloc_zeroed takes it.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if refused() {
            return core::ptr::null_mut();
        }
        // SAFETY: `ptr` was taken from System with `layout` (alloc above).
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` was taken from System with `layout` (alloc above).
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[cfg(test)]
#[global_allocator]
static HEAP: Heap = Heap;

/// `f` run with every allocation of this thread refused, and how many
/// were asked for. `f` must not panic: its message could not be made.
pub fn refusing<R>(f: impl FnOnce() -> R) -> (R, usize) {
    REFUSED.with(|n| n.set(0));
    REFUSE.with(|r| r.set(true));
    let out = f();
    REFUSE.with(|r| r.set(false));
    (out, REFUSED.with(Cell::get))
}
