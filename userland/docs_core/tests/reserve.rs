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

//! A count in a pack may be as large as the bytes left, so each nested
//! list once reserved room for that many items before reading one. This
//! binary counts the heap a forged pack takes to show it does not.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use nonos_docs_core::pack::Cursor;

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system allocator with the layout it came
// with; the counters only add and take away sizes, and touch no block.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = HELD.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
        PEAK.fetch_max(now, Ordering::SeqCst);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn a_forged_count_reserves_no_more_than_it_reads() {
    // Lists each claiming as many items as bytes are left, sixty deep:
    // each reservation once took the whole count.
    let mut buf = Vec::new();
    let mut left = 1usize << 20;
    for _ in 0..60 {
        buf.push(1);
        buf.push(4);
        buf.push(0);
        for b in leb(left as u32 - 8) {
            buf.push(b);
        }
        buf.push(0);
        left -= 8;
    }
    buf.resize(1 << 20, 0xff);
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    assert_eq!(Cursor::new(&buf).blocks(), None);
    let grew = PEAK.load(Ordering::SeqCst) - before;
    assert!(grew < 1 << 20, "reading took {grew} bytes");
}

fn leb(mut v: u32) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return out;
        }
        out.push(b | 0x80);
    }
}
