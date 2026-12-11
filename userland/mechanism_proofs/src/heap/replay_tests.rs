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
//! The blocks the City asked its heap for at 4K with motion on (the trace
//! city_proofs frames trace_4k.rs writes), replayed against the libc heap
//! itself: an 8 MiB floor growing to the 128 MiB cap the City asks for.
//! Every block is given, and after each block of a MiB or more the heap
//! could give the largest block asked for so far again, from a free block
//! or from room under its cap: what was given and taken back left no hole
//! too small for what comes next. So too with a kernel that maps no range
//! longer than 16 MiB, the growth made of smaller pieces.

use core::alloc::{GlobalAlloc, Layout};
use std::collections::HashMap;

use super::failed::largest;
use super::growth::{CAP, MAPPED};
use super::growth_tests::{heap, serial};
use crate::mem::longest;

const TRACE: &[u8] = include_bytes!("../../vectors/city_4k_motion.trace");
const MIB: usize = 1 << 20;

fn layout(size: usize) -> Layout {
    Layout::from_size_align(size.max(1), 16).unwrap()
}

fn replay(kernel_longest: Option<usize>) {
    let _s = serial();
    let h = heap(8 * MIB, 128 * MIB);
    longest(kernel_longest);
    let (mut held, mut most) = (HashMap::new(), 0usize);
    for ev in TRACE.chunks_exact(13) {
        let word = |at: usize| u32::from_le_bytes(ev[at..at + 4].try_into().unwrap()) as usize;
        let (size, a, b) = (word(1), word(5), word(9));
        match ev[0] {
            0 => {
                // SAFETY: a valid layout; the block is given back in it.
                let p = unsafe { h.alloc(layout(size)) };
                assert!(!p.is_null(), "a block of {size} B refused");
                held.insert(a, (p, size));
            }
            1 => {
                let (p, size) = held.remove(&a).expect("a block the trace made");
                // SAFETY: `p` came from `h` in this layout.
                unsafe { h.dealloc(p, layout(size)) };
            }
            _ => {
                let (p, old) = held.remove(&a).expect("a block the trace made");
                // SAFETY: `p` came from `h` in the layout of `old`.
                let q = unsafe { h.realloc(p, layout(old), size.max(1)) };
                assert!(!q.is_null(), "a block grown to {size} B refused");
                held.insert(b, (q, size));
            }
        }
        most = most.max(size);
        if size >= MIB {
            let o = core::sync::atomic::Ordering::Relaxed;
            let room = CAP.load(o).saturating_sub(MAPPED.load(o));
            let free = largest(h.regions(), MAPPED.load(o));
            assert!(
                free.max(room) >= most,
                "after {size} B: free {free}, room {room}, most {most}"
            );
        }
    }
    longest(None);
    for (_, (p, size)) in held {
        // SAFETY: each block still held came from `h` in the layout of its size.
        unsafe { h.dealloc(p, layout(size)) };
    }
}

#[test]
fn the_city_at_4k_never_leaves_the_heap_too_holed_for_its_largest_block() {
    replay(None);
}

#[test]
fn nor_with_a_kernel_that_maps_no_range_over_16_mib() {
    replay(Some(16 * MIB));
}
