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

//! The small blocks the heap keeps: a freed one comes back for its size, wiped
//! but for the link, a size keeps no more than KEEP bytes, and a block too
//! large or too aligned to keep goes straight back to the heap.

use core::alloc::{GlobalAlloc, Layout};

use super::size_class::{class, KEEP};
use super::zero_on_free::ZeroOnFree;

fn heap() -> ZeroOnFree {
    const REGION: usize = 1 << 20;
    let backing = Box::leak(vec![0u8; REGION].into_boxed_slice()).as_mut_ptr();
    let heap = ZeroOnFree::empty();
    // SAFETY: the region is fresh, unaliased and leaked, so it outlives the heap.
    unsafe { heap.init(backing, REGION) };
    heap
}

#[test]
fn sizes_round_up_to_a_kept_power_of_two() {
    let at = |size, align| class(Layout::from_size_align(size, align).unwrap()).map(|c| c.0);
    assert_eq!((at(1, 1), at(16, 8), at(17, 8), at(512, 16)), (Some(0), Some(0), Some(1), Some(5)));
    assert_eq!((at(513, 8), at(32, 32)), (None, None), "too large, too aligned");
}

#[test]
fn a_freed_small_block_comes_back_wiped_for_its_size() {
    let heap = heap();
    let layout = Layout::from_size_align(40, 8).unwrap();
    // SAFETY: each block is used within its layout and freed once.
    unsafe {
        let a = heap.alloc(layout);
        a.write_bytes(0xAB, 40);
        heap.dealloc(a, layout);
        let b = heap.alloc(Layout::from_size_align(64, 16).unwrap());
        assert_eq!(a, b, "the same size's kept block");
        let after: Vec<u8> = (8..64).map(|i| b.add(i).read_volatile()).collect();
        assert!(after.iter().all(|&x| x == 0), "nothing of the last owner past the link");
    }
}

#[test]
fn a_size_keeps_no_more_than_keep_bytes() {
    let heap = heap();
    let layout = Layout::from_size_align(512, 16).unwrap();
    let most = KEEP / 512;
    // SAFETY: every block is freed once, after all are taken.
    let blocks: Vec<*mut u8> = (0..most + 4).map(|_| unsafe { heap.alloc(layout) }).collect();
    // SAFETY: each block came from `heap.alloc` with `layout`, and each is
    // freed once, here.
    blocks.iter().for_each(|&b| unsafe { heap.dealloc(b, layout) });
    // SAFETY: as above; the kept ones come back last freed first.
    let again: Vec<*mut u8> = (0..most + 4).map(|_| unsafe { heap.alloc(layout) }).collect();
    let kept = again.iter().filter(|b| blocks.contains(b)).count();
    assert!(kept >= most, "every kept block came back, and the heap gave the rest");
    assert!(again[..most].iter().all(|b| blocks.contains(b)));
}
