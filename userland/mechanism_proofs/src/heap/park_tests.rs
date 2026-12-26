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
