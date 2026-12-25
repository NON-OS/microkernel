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

//! A pass-through allocator that, for the one block a test names, keeps
//! what the block held at the moment it was freed, and counts each thread
//! allocations so a test can show a path makes none. A thread can also
//! give itself a heap that is nearly full (`with_heap_left`): past the
//! bytes it allows, an allocation fails, as it does in a kernel whose heap
//! is spent; or have one allocation of its own fail, the nth it makes
//! (`with_nth_alloc_failing`), whatever its size.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

const KEEP: usize = 64;

struct Watching;

static WATCHED: AtomicUsize = AtomicUsize::new(0);
static SEEN: spin::Mutex<([u8; KEEP], usize)> = spin::Mutex::new(([0; KEEP], 0));
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

std::thread_local! {
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
    /// Bytes this thread has allocated and not freed.
    static LIVE: Cell<i64> = const { Cell::new(0) };
    /// The most `LIVE` may reach; i64::MAX for no limit.
    static LIMIT: Cell<i64> = const { Cell::new(i64::MAX) };
    /// Allocations to let through before one fails; u64::MAX for none.
    static FAIL_IN: Cell<u64> = const { Cell::new(u64::MAX) };
}

// SAFETY: every block comes from System and goes back to it with the
// same layout; the watch only copies bytes out before the free.
unsafe impl GlobalAlloc for Watching {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.with(|n| n.set(n.get() + 1));
        let fail = FAIL_IN.with(|n| match n.get() {
            u64::MAX => false,
            0 => {
                n.set(u64::MAX);
                true
            }
            k => {
                n.set(k - 1);
                false
            }
        });
        if fail {
            return core::ptr::null_mut();
        }
        let size = layout.size() as i64;
        let live = LIVE.with(Cell::get);
        if live.saturating_add(size) > LIMIT.with(Cell::get) {
            return core::ptr::null_mut();
        }
        // SAFETY: the `alloc` request of the caller, passed to System unchanged.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            LIVE.with(|n| n.set(live + size));
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        if WATCHED.compare_exchange(p as usize, 0, SeqCst, SeqCst).is_ok() {
            let n = layout.size().min(KEEP);
            let mut seen = SEEN.lock();
            // SAFETY: `p` is a live block of `layout.size()` bytes until freed below.
            unsafe { core::ptr::copy_nonoverlapping(p, seen.0.as_mut_ptr(), n) };
            seen.1 = n;
        }
        LIVE.with(|n| n.set(n.get() - layout.size() as i64));
        // SAFETY: `p` came from System through `alloc` above, with this layout,
        // as the caller `dealloc` contract says.
        unsafe { System.dealloc(p, layout) }
    }
}

#[global_allocator]
static WATCHING: Watching = Watching;

/// What the block at `p` held when it was freed during `f`; empty when it
/// was not freed.
pub(super) fn freed_bytes(p: *const u8, f: impl FnOnce()) -> Vec<u8> {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    SEEN.lock().1 = 0;
    WATCHED.store(p as usize, SeqCst);
    f();
    WATCHED.store(0, SeqCst);
    let seen = SEEN.lock();
    seen.0[..seen.1].to_vec()
}

/// How many allocations this thread made during `f`, with its result.
pub fn allocs_during<R>(f: impl FnOnce() -> R) -> (u64, R) {
    let before = ALLOCS.with(Cell::get);
    let r = f();
    (ALLOCS.with(Cell::get) - before, r)
}

/// Bytes this thread holds allocated, counted from its start.
pub fn live_bytes() -> i64 {
    LIVE.with(Cell::get)
}

/// `f` with a heap that has `left` bytes free for this thread: an
/// allocation past them fails.
pub fn with_heap_left<R>(left: usize, f: impl FnOnce() -> R) -> R {
    let before = LIMIT.with(Cell::get);
    LIMIT.with(|l| l.set(LIVE.with(Cell::get).saturating_add(left as i64)));
    let r = f();
    LIMIT.with(|l| l.set(before));
    r
}

/// `f` with the allocation of this thread at index `n` (from 0) failing, and
/// every other one let through; with whether one failed.
pub fn with_nth_alloc_failing<R>(n: u64, f: impl FnOnce() -> R) -> (bool, R) {
    FAIL_IN.with(|c| c.set(n));
    let r = f();
    let failed = FAIL_IN.with(|c| c.replace(u64::MAX)) == u64::MAX;
    (failed, r)
}
