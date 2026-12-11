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
//! The shelf hands a freed large block back only for the same size and
//! alignment, zeroes it when asked, and keeps no more than its budget.

use super::kept::Kept;
use std::alloc::{GlobalAlloc, Layout};

const MIB: usize = 1 << 20;

#[test]
fn a_freed_large_block_comes_back_for_the_same_layout() {
    let k = Kept::new();
    let l = Layout::from_size_align(4 * MIB, 64).unwrap();
    // SAFETY: each block is freed once, with the layout it was asked for.
    unsafe {
        let p = k.alloc(l);
        p.write_bytes(7, l.size());
        k.dealloc(p, l);
        let other = Layout::from_size_align(4 * MIB + 64, 64).unwrap();
        let q = k.alloc(other);
        assert_ne!(p, q, "another size is not handed the kept block");
        let r = k.alloc_zeroed(l);
        assert_eq!(p, r);
        assert!(core::slice::from_raw_parts(r, l.size()).iter().all(|&b| b == 0));
        k.dealloc(q, other);
        k.dealloc(r, l);
    }
}

#[test]
fn small_blocks_and_blocks_past_the_budget_are_not_kept() {
    let k = Kept::new();
    let small = Layout::from_size_align(4096, 8).unwrap();
    let huge = Layout::from_size_align(1100 * MIB, 64).unwrap();
    // SAFETY: each block is freed once, with the layout it was asked for.
    unsafe {
        k.dealloc(k.alloc(small), small);
        let p = k.alloc(huge);
        if !p.is_null() {
            k.dealloc(p, huge);
        }
    }
    assert!(k.take(small).is_none(), "a small block goes back to the system");
    assert!(k.take(huge).is_none(), "a block over the byte budget is returned to the system");
}

#[test]
fn growing_through_the_threshold_keeps_the_contents() {
    let k = Kept::new();
    let l = Layout::from_size_align(512 * 1024, 16).unwrap();
    // SAFETY: the block is grown once and freed with its final layout.
    unsafe {
        let p = k.alloc(l);
        p.write_bytes(9, l.size());
        let q = k.realloc(p, l, 3 * MIB);
        assert!(core::slice::from_raw_parts(q, l.size()).iter().all(|&b| b == 9));
        k.dealloc(q, Layout::from_size_align(3 * MIB, 16).unwrap());
    }
}
