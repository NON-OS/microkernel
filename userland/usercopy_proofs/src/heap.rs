// NONOS Operating System (AGPL-3.0-or-later)
//! A heap that refuses every allocation while the thread that asks has
//! said so, and counts what it refused: so a test can drive a buffer the
//! kernel takes fallibly to its refusal, and see that one it must not take
//! was never asked for. It also counts the bytes each thread holds, so a
//! test sees the heap come back to where it started.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static REFUSE: Cell<bool> = const { Cell::new(false) };
    static ALLOW: Cell<usize> = const { Cell::new(0) };
    static REFUSED: Cell<usize> = const { Cell::new(0) };
    static LIVE: Cell<isize> = const { Cell::new(0) };
}

fn held(delta: isize) {
    let _ = LIVE.try_with(|n| n.set(n.get() + delta));
}

pub struct Heap;

fn refused() -> bool {
    let left = ALLOW.try_with(Cell::get).unwrap_or(0);
    let mut on = REFUSE.try_with(Cell::get).unwrap_or(false);
    if on && left > 0 {
        let _ = ALLOW.try_with(|n| n.set(left - 1));
        on = false;
    }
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
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            held(layout.size() as isize);
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if refused() {
            return core::ptr::null_mut();
        }
        // SAFETY: the layout is the caller's, as GlobalAlloc::alloc_zeroed takes it.
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            held(layout.size() as isize);
        }
        p
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if refused() {
            return core::ptr::null_mut();
        }
        // SAFETY: `ptr` was taken from System with `layout` (alloc above).
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            held(new_size as isize - layout.size() as isize);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        held(-(layout.size() as isize));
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

/// `f` run with the first `allowed` allocations of this thread made and
/// every one after them refused, as a heap that runs out partway; and how
/// many were refused.
pub fn refusing_from<R>(allowed: usize, f: impl FnOnce() -> R) -> (R, usize) {
    ALLOW.with(|n| n.set(allowed));
    let got = refusing(f);
    ALLOW.with(|n| n.set(0));
    got
}

/// `f` run with this thread's allocations made whatever a test asked: what
/// stands in for code outside the one under test takes its memory here.
pub fn unrefused<R>(f: impl FnOnce() -> R) -> R {
    let (was, left) = (REFUSE.with(|r| r.replace(false)), ALLOW.with(|n| n.replace(0)));
    let out = f();
    REFUSE.with(|r| r.set(was));
    ALLOW.with(|n| n.set(left));
    out
}

/// The bytes this thread holds on the heap now, net of what it gave back.
pub fn live() -> isize {
    LIVE.with(Cell::get)
}
