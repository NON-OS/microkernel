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

//! The step the heap of libc grows by (heap/growth.rs `step`), a pure function of
//! what is mapped, the cap and the block, and the region table bound
//! (heap/regions.rs): MAX ranges apart, then only one that meets the last.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;

use super::growth::{step, FLOOR, STEP_MAX};
use super::growth_tests::serial;
use super::regions::{Regions, MAX};
use crate::mem::{mk_mmap, reset};

const KIB: usize = 1 << 10;
const MIB: usize = 1 << 20;

#[test]
fn a_step_doubles_from_the_floor_to_a_piece_within_the_cap() {
    assert_eq!(step(0, 16 * MIB, 100), Some(FLOOR), "at least the floor");
    assert_eq!(step(FLOOR, 64 * MIB, 4 * KIB), Some(FLOOR), "doubles");
    assert_eq!(step(8 * MIB, 12 * MIB, 4 * KIB), Some(4 * MIB), "held to the cap");
    assert_eq!(step(256 * MIB, 1 << 30, 1), Some(STEP_MAX), "at most a piece");
    assert_eq!(step(0, 1 << 30, 100 * MIB + 1), Some(100 * MIB + 4 * KIB), "a big block");
    assert_eq!(step(16 * MIB, 16 * MIB, 1), None, "no room");
    assert_eq!(step(0, 16 * MIB, 32 * MIB), None, "a block past the cap");
    assert_eq!(step(0, 16 * MIB, 0), None);
    assert_eq!(step(0, usize::MAX, usize::MAX), None, "no overflow");
}

#[test]
fn the_region_table_has_a_bound_and_a_meeting_range_extends() {
    let _s = serial();
    reset();
    let r = Regions::new();
    let bufs: Vec<*mut u8> =
        (0..=MAX).map(|_| mk_mmap(null_mut(), 8 * KIB, 3, 0x22, -1, 0)).collect();
    for &b in &bufs[..MAX] {
        // SAFETY: fresh host memory, one add at a time.
        assert!(unsafe { r.add(b, 4 * KIB) });
    }
    assert!(r.full());
    // SAFETY: as above; the second half of the buffer of the last region.
    assert!(!unsafe { r.add(bufs[MAX], 4 * KIB) }, "no slot left");
    // SAFETY: the upper 4 KiB of the 8 KiB host buffer of the last region,
    // starting where that region ends, unused by anything else.
    assert!(unsafe { r.add(bufs[MAX - 1].wrapping_add(4 * KIB), 4 * KIB) }, "meets the last");
}

#[test]
fn a_freed_block_goes_back_to_the_region_whose_range_holds_it() {
    let _s = serial();
    reset();
    let r = Regions::new();
    let (a, b) = (
        mk_mmap(null_mut(), 8 * KIB, 3, 0x22, -1, 0),
        mk_mmap(null_mut(), 64 * KIB, 3, 0x22, -1, 0),
    );
    // SAFETY: two fresh host ranges apart from each other, one add at a time.
    assert!(unsafe { r.add(a, 4 * KIB) } && unsafe { r.add(b, 64 * KIB) });
    let l = Layout::from_size_align(16 * KIB, 16).unwrap();
    // SAFETY: valid layouts; each block is freed in the layout it was taken in.
    let x = unsafe { r.alloc(l) };
    assert!((b as usize..b as usize + 64 * KIB).contains(&(x as usize)), "too big for a");
    // SAFETY: `x` came from `r.alloc(l)` above and is freed once, in `l`.
    unsafe { r.dealloc(x, l) };
    // SAFETY: `l` is a valid nonzero layout; the block is left to the leaked test heap.
    assert_eq!(unsafe { r.alloc(l) }, x, "back in b, where it came from");
    // A pointer no region holds is never handed to the list of any region.
    // SAFETY: Regions::dealloc only compares the address with each range;
    // one outside them all is dropped unread, which is what this checks.
    unsafe { r.dealloc(0x1000 as *mut u8, l) };
    let small = Layout::from_size_align(1024, 16).unwrap();
    // SAFETY: `small` is a valid nonzero layout; the block stays with the test heap.
    assert!((a as usize..a as usize + 4 * KIB).contains(&(unsafe { r.alloc(small) } as usize)));
}
