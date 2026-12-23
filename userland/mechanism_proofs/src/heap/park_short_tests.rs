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

//! Runs parked while memory is short (park.rs): a run the kernel cannot back
//! again keeps its place, no new range is mapped over it, and the whole room
//! returns with memory, however often it ran short. Only pages another
//! mapping took are lost, and a new range over them frees to itself.

use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::Ordering;

use super::growth::MAPPED;
use super::growth_tests::{heap, serial, take};
use super::park::{KEEP, RUN};
use super::zero_on_free::ZeroOnFree;
use crate::mem::{from_now, longest, occupy};

const MIB: usize = 1 << 20;

fn free(h: &ZeroOnFree, block: *mut u8, bytes: usize) {
    // SAFETY: the tests free each block once, in the layout `take` took it in.
    unsafe { h.dealloc(block, Layout::from_size_align(bytes, 16).unwrap()) }
}

/// A block of the heap that is mapped throughout, and written.
fn whole(h: &ZeroOnFree, bytes: usize) -> *mut u8 {
    let p = take(h, bytes);
    assert!(!p.is_null(), "{} MiB refused", bytes / MIB);
    // SAFETY: the block just taken; the arena backs every address of it.
    unsafe {
        assert!((0..bytes).step_by(4096).all(|i| *p.add(i) != 0xEE), "an unmapped page in it");
        p.write_bytes(0x5A, bytes);
    }
    p
}

fn regions(h: &ZeroOnFree) -> usize {
    h.regions().count.load(Ordering::Relaxed)
}

#[test]
fn a_heap_that_starts_short_reaches_its_cap_each_time_memory_frees() {
    let _s = serial();
    let h = heap(8 * MIB, 128 * MIB);
    from_now(Some(1), None);
    assert!(take(h, 64 * MIB).is_null(), "memory short from the start");
    from_now(None, None);
    let mut most = 0;
    // More rounds than the table has regions, so none may cost a slot.
    for round in 0..40 {
        let peak = whole(h, 64 * MIB);
        most = most.max(MAPPED.load(Ordering::Relaxed));
        free(h, peak, 64 * MIB);
        assert!(MAPPED.load(Ordering::Relaxed) <= KEEP + 8 * MIB + RUN, "round {round}");
        from_now(Some(1), None);
        assert!(take(h, 64 * MIB).is_null(), "round {round}: nothing to map");
        from_now(None, None);
    }
    assert!(regions(h) <= 2, "{} regions", regions(h));
    let last = whole(h, 64 * MIB);
    assert!(MAPPED.load(Ordering::Relaxed) <= most, "the same pages, none beside them");
    free(h, last, 64 * MIB);
}

#[test]
fn a_run_comes_back_in_pieces_when_no_large_one_can_be_backed() {
    let _s = serial();
    let h = heap(8 * MIB, 256 * MIB);
    let peak = whole(h, 64 * MIB);
    free(h, peak, 64 * MIB);
    let had = regions(h);
    longest(Some(3 * MIB));
    let again = whole(h, 48 * MIB);
    longest(None);
    assert!((peak as usize..peak as usize + 64 * MIB).contains(&(again as usize)));
    assert_eq!(regions(h), had, "no range beside the pieces");
}

#[test]
fn a_range_by_hand_is_refused_while_a_run_cannot_come_back() {
    let _s = serial();
    let h = heap(8 * MIB, 256 * MIB);
    let peak = whole(h, 64 * MIB);
    free(h, peak, 64 * MIB);
    let had = regions(h);
    longest(Some(MIB / 2));
    assert!(super::growth::by_hand(h.regions(), MIB / 2).is_err(), "it would land in the run");
    longest(None);
    assert_eq!(super::growth::by_hand(h.regions(), MIB), Ok(()));
    assert!(regions(h) <= had + 1);
    whole(h, 64 * MIB);
}

#[test]
fn a_piece_taken_by_another_mapping_is_all_that_is_lost() {
    let _s = serial();
    let h = heap(8 * MIB, 256 * MIB);
    let peak = whole(h, 64 * MIB);
    free(h, peak, 64 * MIB);
    let hole = (peak as usize..peak as usize + 64 * MIB)
        .step_by(4096)
        // SAFETY: the arena backs every address, mapped or not.
        .find(|&a| unsafe { *(a as *const u8) } == 0xEE)
        .expect("a parked page");
    occupy(hole + RUN);
    let blocks: Vec<*mut u8> = (0..90).map(|_| whole(h, 2 * MIB)).collect();
    let mut at: Vec<usize> = blocks.iter().map(|&b| b as usize).collect();
    at.sort_unstable();
    assert!(at.windows(2).all(|w| w[0] + 2 * MIB <= w[1]), "no two blocks meet");
    assert!(at.iter().all(|&a| hole + RUN < a || a + 2 * MIB <= hole + RUN), "nor the mapping");
    blocks.iter().for_each(|&b| free(h, b, 2 * MIB));
    let again: Vec<*mut u8> = (0..90).map(|_| whole(h, 2 * MIB)).collect();
    let mut at: Vec<usize> = again.iter().map(|&b| b as usize).collect();
    at.sort_unstable();
    assert!(at.windows(2).all(|w| w[0] + 2 * MIB <= w[1]), "each freed to its own region");
}
