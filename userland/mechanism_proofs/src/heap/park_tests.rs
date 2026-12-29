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

//! The heap of libc gives whole free pages back after a peak (park.rs): a
//! large block freed past what the heap keeps leaves the heap as runs the
//! kernel unmaps, nothing writes into a parked run, and the next shortage
//! takes a run back at its own address before any new range is mapped.

use core::alloc::{GlobalAlloc, Layout};

use super::growth::MAPPED;
use super::growth_tests::{heap, serial};
use super::park::{next_run, to_give, KEEP, RUN, RUN_MAX};
use crate::mem::{maps, occupy};

const MIB: usize = 1 << 20;

fn big(mib: usize) -> Layout {
    Layout::from_size_align(mib * MIB, 16).unwrap()
}

/// Pages of the 64 MiB at `peak` that read as unmapped (0xEE, crate::mem).
fn parked_pages(peak: *mut u8) -> usize {
    let span = peak as usize..peak as usize + 64 * MIB;
    // SAFETY: the arena backs every address, mapped or not, for the run.
    span.step_by(4096).filter(|&a| unsafe { *(a as *const u8) } == 0xEE).count()
}

#[test]
fn the_heap_keeps_some_and_gives_whole_runs() {
    assert_eq!(to_give(KEEP), 0);
    assert_eq!(to_give(KEEP + RUN - 1), 0, "less than a run is kept");
    assert_eq!(to_give(KEEP + 3 * RUN + 5), 3 * RUN);
    assert_eq!(next_run(RUN - 1), None);
    assert_eq!(next_run(3 * RUN), Some(2 * RUN), "the largest power of two within");
    assert_eq!(next_run(usize::MAX), Some(RUN_MAX), "one map takes a run back");
}

#[test]
fn a_peak_freed_goes_back_and_nothing_writes_into_it() {
    let _s = serial();
    let h = heap(8 * MIB, 256 * MIB);
    // SAFETY: valid layouts; each block is freed in the layout it was taken in.
    let peak = unsafe { h.alloc(big(64)) };
    assert!(!peak.is_null());
    let mapped = MAPPED.load(core::sync::atomic::Ordering::Relaxed);
    // SAFETY: `peak` came from this heap with this very layout, and once.
    unsafe { h.dealloc(peak, big(64)) };
    let after = MAPPED.load(core::sync::atomic::Ordering::Relaxed);
    let given = mapped - after;
    assert!(given >= 32 * MIB && mapped - given >= KEEP, "{} MiB given back", given / MIB);
    // Small blocks come from what is kept; the parked runs read 0xEE untouched.
    let small: Vec<*mut u8> =
        // SAFETY: one page at 16 is a valid layout; each block is checked below.
        (0..256).map(|_| unsafe { h.alloc(Layout::from_size_align(4096, 16).unwrap()) }).collect();
    assert!(small.iter().all(|p| !p.is_null()));
    let parked = parked_pages(peak);
    assert!(parked * 4096 >= given / 2, "{parked} pages still as unmapped");
}

#[test]
fn a_shortage_takes_a_parked_run_back_before_mapping_new() {
    let _s = serial();
    let h = heap(8 * MIB, 256 * MIB);
    // SAFETY: valid layouts, freed as taken.
    let peak = unsafe { h.alloc(big(64)) };
    let at_peak = MAPPED.load(core::sync::atomic::Ordering::Relaxed);
    // SAFETY: `peak` came from this heap with this very layout, and once.
    unsafe { h.dealloc(peak, big(64)) };
    let given_pages = parked_pages(peak);
    let before = maps().len();
    // SAFETY: a valid layout; the block stays taken until the test ends.
    let again = unsafe { h.alloc(big(48)) };
    assert!(!again.is_null());
    let fresh: Vec<usize> = maps()[before..].to_vec();
    assert!(fresh.iter().all(|&len| len <= RUN_MAX), "{fresh:?}");
    assert!(
        again as usize >= peak as usize && (again as usize) < peak as usize + 64 * MIB,
        "the same pages"
    );
    let now = MAPPED.load(core::sync::atomic::Ordering::Relaxed);
    assert!(now <= at_peak, "a smaller peak maps no more than the first did");
    assert!(parked_pages(peak) + ((32 * MIB) >> 12) <= given_pages, "the parked runs came back");
    // SAFETY: the block is 48 MiB the heap handed out, mapped again.
    unsafe { again.write_bytes(0x5A, 48 * MIB) };
}

#[test]
fn a_run_whose_address_was_taken_stays_out_and_the_heap_grows_instead() {
    let _s = serial();
    let h = heap(8 * MIB, 256 * MIB);
    // SAFETY: valid layouts, freed as taken.
    let peak = unsafe { h.alloc(big(64)) };
    // SAFETY: `peak` came from this heap with this very layout, and once.
    unsafe { h.dealloc(peak, big(64)) };
    for page in (peak as usize..peak as usize + 64 * MIB).step_by(4096) {
        occupy(page);
    }
    // SAFETY: a valid layout; the block is not used after the heap is gone.
    let again = unsafe { h.alloc(big(48)) };
    assert!(!again.is_null(), "a new range serves it");
    let unmapped = (again as usize..again as usize + 48 * MIB)
        .step_by(4096)
        // SAFETY: the arena backs every address of the block, mapped or not.
        .filter(|&a| unsafe { *(a as *const u8) } == 0xEE)
        .count();
    assert_eq!(unmapped, 0, "no page handed out is one given back");
}

#[test]
fn a_run_joins_the_parked_run_it_meets() {
    use super::park::{joined, meets};
    let (a, m) = (0x1000_0000usize, MIB);
    assert!(meets(a, m, a + m, m), "right after");
    assert!(meets(a + m, m, a, m), "right before");
    assert!(!meets(a, m, a + 2 * m, m), "a gap between");
    assert!(!meets(a, RUN_MAX, a + RUN_MAX, m), "past RUN_MAX together");
    assert!(meets(a, RUN_MAX - m, a + RUN_MAX - m, m), "up to RUN_MAX");
    assert_eq!(joined(0, 0, a, m), (a, m), "an empty slot takes the run");
    assert_eq!(joined(a, m, a + m, m), (a, 2 * m));
    assert_eq!(joined(a + m, m, a, m), (a, 2 * m));
}

/// The password hash takes its work area as 64 pieces of 1 MiB, in order,
/// and frees them in the same order once the hash is made. All of it but
/// what the heap keeps goes back to the kernel, though there are only
/// SLOTS places for parked runs.
#[test]
fn a_work_area_freed_a_piece_at_a_time_goes_back_whole() {
    use super::park::SLOTS;
    let _s = serial();
    let h = heap(8 * MIB, 256 * MIB);
    let piece = Layout::from_size_align(1024 * 1024, 8).unwrap();
    // SAFETY: valid layouts; each piece is freed once, in the layout it was taken in.
    let pieces: Vec<*mut u8> = (0..64).map(|_| unsafe { h.alloc(piece) }).collect();
    assert!(pieces.iter().all(|p| !p.is_null()));
    let at_peak = MAPPED.load(core::sync::atomic::Ordering::Relaxed);
    for &p in &pieces {
        // SAFETY: each came from this heap with this layout, and is freed once.
        unsafe { h.dealloc(p, piece) };
    }
    let given = at_peak - MAPPED.load(core::sync::atomic::Ordering::Relaxed);
    const { assert!(SLOTS < 64, "more pieces than places, as in the keyring") };
    assert!(given >= 64 * MIB - KEEP - 2 * RUN, "{} MiB of 64 given back", given / MIB);
}
