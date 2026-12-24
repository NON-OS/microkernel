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

//! A block the kernel heap frees keeps none of what it held: the allocator
//! of src/memory/heap as it ships, over an arena of host memory, is handed
//! blocks filled with a generated pattern, frees them, and the whole arena
//! is read for any eight bytes of the pattern in a row. So a key, a
//! passphrase or a plaintext a system call held on the heap is gone once
//! its buffer drops, on the error return as on success.

use core::alloc::{GlobalAlloc, Layout};
use std::collections::HashSet;

use crate::kernel_heap::types::SecureHeapAllocator;

const ARENA: usize = 1 << 20;

/// An allocator over a fresh arena of its own, and the arena.
fn heap() -> (&'static SecureHeapAllocator, &'static mut [u8]) {
    let arena: &'static mut [u8] = Box::leak(vec![0u8; ARENA + 4096].into_boxed_slice());
    let start = arena.as_mut_ptr().align_offset(4096);
    let arena = &mut arena[start..start + ARENA];
    let heap: &'static SecureHeapAllocator = Box::leak(Box::new(SecureHeapAllocator::new()));
    // SAFETY: the arena is leaked, so it outlives the allocator, and nothing
    // else writes it while the allocator holds it.
    unsafe { heap.init(arena.as_mut_ptr(), ARENA) };
    (heap, arena)
}

/// Byte `i` of the pattern: no run of eight of them is a run of a header,
/// a canary, a free-list word or zero.
fn mark(i: usize) -> u8 {
    (i.wrapping_mul(37) % 251) as u8 ^ 0xA5
}

/// Whether any eight bytes of the pattern in a row are left in `arena`.
fn kept(arena: &[u8], len: usize) -> bool {
    let runs: HashSet<[u8; 8]> =
        (0..len.saturating_sub(7)).map(|i| core::array::from_fn(|k| mark(i + k))).collect();
    arena.windows(8).any(|w| runs.contains(w))
}

fn filled(heap: &SecureHeapAllocator, layout: Layout) -> *mut u8 {
    // SAFETY: a layout of nonzero size, as the tests ask.
    let p = unsafe { heap.alloc(layout) };
    assert!(!p.is_null(), "{layout:?}");
    for i in 0..layout.size() {
        // SAFETY: `p` holds `layout.size()` bytes.
        unsafe { p.add(i).write(mark(i)) };
    }
    p
}

#[test]
fn a_freed_block_keeps_no_run_of_what_it_held_at_any_size() {
    for size in [8, 13, 32, 100, 255, 4096, 4099, 70_000] {
        let (heap, arena) = heap();
        let layout = Layout::from_size_align(size, 8).expect("a layout");
        let p = filled(heap, layout);
        assert!(kept(arena, size), "{size}: the pattern is in the arena while held");
        // SAFETY: `p` came from this allocator for `layout`, not freed since.
        unsafe { heap.dealloc(p, layout) };
        assert!(!kept(arena, size), "{size}: a run of the freed block is still in the heap");
    }
}

#[test]
fn a_block_grown_in_place_or_moved_leaves_no_run_behind() {
    let (heap, arena) = heap();
    let layout = Layout::from_size_align(512, 16).expect("a layout");
    let p = filled(heap, layout);
    // Something after it, so the block cannot grow where it is.
    let pin = filled(heap, Layout::from_size_align(64, 8).expect("a layout"));
    // SAFETY: `p` came from this allocator for `layout`; 4096 is nonzero.
    let q = unsafe { heap.realloc(p, layout, 4096) };
    assert!(!q.is_null());
    let grown = Layout::from_size_align(4096, 16).expect("a layout");
    // The copy holds the pattern, the old block none of it: wipe the copy
    // and the pin, and nothing of it may be left anywhere.
    // SAFETY: `q` holds 4096 bytes, and is freed with the layout it has.
    unsafe {
        heap.dealloc(q, grown);
        heap.dealloc(pin, Layout::from_size_align(64, 8).expect("a layout"));
    }
    assert!(!kept(arena, 512), "a run of the moved block is still in the heap");
}

#[test]
fn many_freed_blocks_of_mixed_sizes_leave_nothing() {
    let (heap, arena) = heap();
    let mut held = Vec::new();
    for round in 0..64usize {
        let size = 16 + (round * 97) % 3000;
        let layout = Layout::from_size_align(size, 8).expect("a layout");
        held.push((filled(heap, layout), layout));
        if round % 3 == 2 {
            let (p, l) = held.swap_remove(round % held.len());
            // SAFETY: `p` came from this allocator for `l`, not freed since.
            unsafe { heap.dealloc(p, l) };
        }
    }
    for (p, l) in held.drain(..) {
        // SAFETY: each `p` came from this allocator for its `l` and is freed once.
        unsafe { heap.dealloc(p, l) };
    }
    assert!(!kept(arena, 3016), "a run of a freed block is still in the heap");
}

#[test]
fn the_reader_finds_a_run_of_the_pattern_and_passes_a_broken_one() {
    let mut arena = vec![0u8; 64];
    for (i, b) in arena[10..30].iter_mut().enumerate() {
        *b = mark(i);
    }
    assert!(kept(&arena, 20));
    arena[17] = 0;
    arena[25] = 0;
    assert!(!kept(&arena, 20), "no run of eight is whole");
}
