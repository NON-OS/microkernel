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

//! A region growing at its top while threads take and free blocks there:
//! every block freed comes back, so once all are freed the whole range is one
//! block again, never a leak left by a free that found no region holding it.

use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicBool, Ordering};

use super::regions::Regions;

const STEP: usize = 64 << 10;
const STEPS: usize = 64;

#[test]
fn a_block_freed_while_its_region_grows_is_never_lost() {
    let layout = Layout::from_size_align(STEP * STEPS, 4096).unwrap();
    for round in 0..20 {
        // SAFETY: a fresh, nonzero layout; the memory is freed below.
        let base = unsafe { std::alloc::alloc(layout) };
        assert!(!base.is_null());
        let r = Regions::new();
        // SAFETY: the first STEP bytes of a block only this test uses.
        assert!(unsafe { r.add(base, STEP) });
        let done = AtomicBool::new(false);
        std::thread::scope(|s| {
            for t in 0..3 {
                let (r, done) = (&r, &done);
                s.spawn(move || {
                    let size = [256, 4096, STEP / 2][t];
                    let l = Layout::from_size_align(size, 16).unwrap();
                    // Take until the heap is full, so the next take lands in
                    // the top just added, then give all back.
                    let mut held = Vec::new();
                    while !done.load(Ordering::Acquire) {
                        // SAFETY: a nonzero layout; every block is freed below.
                        let p = unsafe { r.alloc(l) };
                        if !p.is_null() {
                            held.push(p as usize);
                            continue;
                        }
                        for p in held.drain(..) {
                            // SAFETY: `p` came from `r` with `l`.
                            unsafe { r.dealloc(p as *mut u8, l) };
                        }
                    }
                    for p in held {
                        // SAFETY: each held block came from `r.alloc(l)` and is freed once.
                        unsafe { r.dealloc(p as *mut u8, l) };
                    }
                });
            }
            for i in 1..STEPS {
                std::thread::yield_now();
                // SAFETY: each step is the next STEP bytes of the same block,
                // starting where the region ends; one adder at a time.
                assert!(unsafe { r.add(base.add(i * STEP), STEP) });
            }
            done.store(true, Ordering::Release);
        });
        // All freed: the whole range, less the bookkeeping of the allocator,
        // is one free block again.
        let whole = Layout::from_size_align(STEP * STEPS - 4096, 16).unwrap();
        // SAFETY: a nonzero layout, freed at once.
        let p = unsafe { r.alloc(whole) };
        assert!(!p.is_null(), "round {round}: a block freed during growth was lost");
        // SAFETY: `p` came from `r.alloc(whole)` just above and is freed once.
        unsafe { r.dealloc(p, whole) };
        // SAFETY: `base` came from the system allocator with `layout`.
        unsafe { std::alloc::dealloc(base, layout) };
    }
}
