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

//! The mmap allocator: a guarded range has a page on each side that nothing
//! else is ever handed, plain ranges still meet end to end (the heap needs
//! them to), and every range, guards included, comes back on release.

use super::mmap_va::MmapVa;

const P: u64 = 4096;
const BASE: u64 = 0x0000_8000_0000;

#[test]
fn plain_ranges_meet_end_to_end_as_the_heap_needs() {
    let mut va = MmapVa::new();
    let a = va.reserve(4).expect("a");
    let b = va.reserve(4).expect("b");
    assert_eq!(a, BASE);
    assert_eq!(b, a + 4 * P);
}

#[test]
fn a_guarded_range_has_a_free_page_either_side() {
    let mut va = MmapVa::new();
    let a = va.reserve(2).expect("a");
    let g = va.reserve_guarded(3).expect("g");
    let b = va.reserve(2).expect("b");
    assert_eq!(g, a + 2 * P + P, "a page between the plain range and the view");
    assert_eq!(b, g + 3 * P + P, "and one after it");
}

#[test]
fn release_gives_back_the_guards_with_the_range() {
    let mut va = MmapVa::new();
    let g = va.reserve_guarded(3).expect("g");
    assert!(va.release(g, 3));
    // Everything came back, so the next plain range starts at the bottom.
    assert_eq!(va.reserve(5), Some(BASE));
}

#[test]
fn a_guarded_range_is_released_only_by_its_own_base_and_length() {
    let mut va = MmapVa::new();
    let g = va.reserve_guarded(2).expect("g");
    assert!(!va.release(g - P, 4), "the outer window is not a range it handed out");
    assert!(!va.release(g, 3));
    assert!(va.release(g, 2));
    assert!(!va.release(g, 2), "twice");
}

#[test]
fn churn_never_puts_a_range_on_a_guard_or_leaks() {
    let mut va = MmapVa::new();
    let mut held: Vec<(u64, u64, bool)> = Vec::new();
    let mut seed = 11u64;
    for _ in 0..20_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let pages = (seed >> 33) % 5 + 1;
        if seed >> 63 == 1 && !held.is_empty() {
            let (b, n, _) = held.swap_remove((seed >> 8) as usize % held.len());
            assert!(va.release(b, n));
            continue;
        }
        let guarded = (seed >> 40) & 1 == 1;
        let base = if guarded { va.reserve_guarded(pages) } else { va.reserve(pages) };
        let b = base.expect("room");
        let (lo, hi) = (b, b + pages * P);
        for &(c, m, g) in &held {
            let (clo, chi) = (c, c + m * P);
            assert!(hi <= clo || chi <= lo, "overlap at {b:#x}");
            // Either side guarded: a page apart at least.
            if guarded || g {
                assert!(hi + P <= clo || chi + P <= lo, "no guard between {b:#x} and {c:#x}");
            }
        }
        held.push((b, pages, guarded));
    }
    for (b, n, _) in held.drain(..) {
        assert!(va.release(b, n));
    }
    assert_eq!(va.reserve(1), Some(BASE), "nothing leaked");
}

#[test]
fn a_view_release_gives_back_a_guarded_range_and_nothing_else() {
    let mut va = MmapVa::new();
    let own = va.reserve(4).expect("a mapping of the process's own");
    let view = va.reserve_guarded(4).expect("a surface view");
    assert!(!va.release_guarded(own, 4), "a plain range is never a view's window");
    assert!(!va.release_guarded(view + P, 3), "nor a part of one");
    assert!(!va.release_guarded(view, 5), "nor a longer one");
    assert!(va.release_guarded(view, 4));
    assert!(!va.release_guarded(view, 4), "twice");
    // The plain range is still held: the next one lands after it.
    assert_eq!(va.reserve(4), Some(own + 4 * P));
}

#[test]
fn views_attached_and_released_for_ever_reuse_one_window() {
    // A 1920x1080 buffer is 2025 pages: a compositor that views a client's
    // buffer and lets it go, frame after frame, holds one window, not one
    // for every view it ever made.
    let mut va = MmapVa::new();
    let first = va.reserve_guarded(2025).expect("view");
    assert!(va.release_guarded(first, 2025));
    for _ in 0..100_000 {
        let v = va.reserve_guarded(2025).expect("room");
        assert_eq!(v, first, "the same window each time");
        assert!(va.release_guarded(v, 2025));
    }
    assert_eq!(va.reserve(1), Some(BASE), "nothing left behind");
}

// Fixed-address mappings take their exact range through reserve_at, under the
// same lock as reserve, so a fixed mapping and an allocator-chosen one in two
// threads of a process are never handed the same pages: whichever comes
// second loses.

fn overlaps(a: u64, an: u64, b: u64, bn: u64) -> bool {
    a < b + bn * P && b < a + an * P
}

#[test]
fn a_reserve_then_a_fixed_range_over_it_exactly_one_wins() {
    let mut va = MmapVa::new();
    let r = va.reserve(8).expect("reserve");
    assert!(!va.reserve_at(r + 2 * P, 2), "the fixed mapping loses to the range already handed out");
    assert!(!va.reserve_at(r - P, 2), "an overlap at the start loses too");
    assert!(va.reserve_at(r + 8 * P, 2), "the next pages are free");
}

#[test]
fn a_fixed_range_then_a_reserve_exactly_one_wins() {
    let mut va = MmapVa::new();
    let fixed = BASE + 16 * P;
    assert!(va.reserve_at(fixed, 4));
    for _ in 0..64 {
        let r = va.reserve(3).expect("room");
        assert!(!overlaps(r, 3, fixed, 4), "reserve never hands out the fixed range");
    }
    assert!(!va.reserve_at(fixed, 4), "nor is it taken twice");
}

#[test]
fn a_fixed_range_skipped_over_is_handed_out_later() {
    let mut va = MmapVa::new();
    // Above the cursor: the gap below the fixed range goes on the free list.
    assert!(va.reserve_at(BASE + 10 * P, 2));
    assert_eq!(va.reserve(10), Some(BASE), "the gap below is used");
    assert_eq!(va.reserve(1), Some(BASE + 12 * P), "and the next range starts after the fixed one");
}

#[test]
fn a_fixed_range_in_a_freed_stretch_is_carved_out_of_it() {
    let mut va = MmapVa::new();
    let a = va.reserve(10).expect("a");
    let b = va.reserve(1).expect("b, so a's release goes to the free list");
    assert!(va.release(a, 10));
    assert!(va.reserve_at(a + 3 * P, 2));
    let left = va.reserve(3).expect("left of it");
    let right = va.reserve(5).expect("right of it");
    assert_eq!(left, a);
    assert_eq!(right, a + 5 * P);
    assert!(!overlaps(right, 5, b, 1));
}

#[test]
fn a_fixed_range_never_lands_on_a_guard_page() {
    let mut va = MmapVa::new();
    let g = va.reserve_guarded(2).expect("view");
    assert!(!va.reserve_at(g - P, 1), "the guard below");
    assert!(!va.reserve_at(g + 2 * P, 1), "the guard above");
}

#[test]
fn a_fixed_range_is_released_by_munmap_like_any_other() {
    let mut va = MmapVa::new();
    let fixed = BASE + 4 * P;
    assert!(va.reserve_at(fixed, 3));
    assert!(va.release(fixed, 3));
    assert!(va.reserve_at(fixed, 3), "free again");
}

#[test]
fn outside_the_window_is_not_the_allocators_to_refuse() {
    let mut va = MmapVa::new();
    assert!(va.reserve_at(0x40_0000, 4), "below the window: untracked, as before");
    assert!(!va.release(0x40_0000, 4), "and not recorded");
    assert!(!va.reserve_at(BASE - P, 2), "straddling the window's edge is refused");
    assert!(!va.reserve_at(BASE + 1, 1), "an unaligned base is refused");
    assert!(!va.reserve_at(BASE, 0), "as is no pages");
}

// A munmap of part of a range gives back that part and keeps the rest, so a
// PROT_NONE stretch can be made writable a piece at a time by unmapping the
// piece and mapping it again at its address, as the C library does for
// musl's thread stacks (no MkMprotect).

#[test]
fn part_of_a_range_comes_back_and_can_be_mapped_again_at_its_address() {
    let mut va = MmapVa::new();
    let b = va.reserve(16).expect("a thread's region");
    let mid = b + 4 * P;
    assert!(va.release(mid, 8), "the middle eight pages come back");
    assert!(va.reserve_at(mid, 8), "and are taken again at their address");
    // Each piece is now a range of its own, released exactly.
    assert!(va.release(b, 4), "the low part");
    assert!(va.release(mid, 8), "the middle, mapped again");
    assert!(va.release(b + 12 * P, 4), "the high part");
    assert_eq!(va.reserve(16), Some(BASE), "nothing left held");
}

#[test]
fn part_of_a_range_is_never_handed_out_twice() {
    let mut va = MmapVa::new();
    let b = va.reserve(10).expect("region");
    assert!(va.release(b + 2 * P, 2));
    let r = va.reserve(2).expect("the freed part");
    assert_eq!(r, b + 2 * P, "the freed part is the only room below the cursor");
    assert!(!va.reserve_at(b, 2), "the low part is still held");
    assert!(!va.reserve_at(b + 4 * P, 6), "and the high part");
}

#[test]
fn a_release_across_two_ranges_takes_its_part_of_each() {
    let mut va = MmapVa::new();
    let a = va.reserve(4).expect("a");
    let c = va.reserve(4).expect("c, right after a");
    assert_eq!(c, a + 4 * P);
    assert!(va.release(a + 2 * P, 4), "the top of a and the bottom of c");
    assert!(va.release(a, 2), "what was left of a");
    assert!(va.release(c + 2 * P, 2), "what was left of c");
    assert_eq!(va.reserve(8), Some(BASE), "all of it back");
}

#[test]
fn a_release_of_pages_not_all_handed_out_gives_back_nothing() {
    let mut va = MmapVa::new();
    let a = va.reserve(4).expect("a");
    assert!(!va.release(a + 2 * P, 4), "runs past what was handed out");
    assert!(!va.reserve_at(a, 4), "so a is still wholly held");
    assert!(!va.release(a + 1, 1), "an unaligned base");
}

#[test]
fn part_of_a_guarded_range_is_never_given_back() {
    let mut va = MmapVa::new();
    let g = va.reserve_guarded(4).expect("view");
    assert!(!va.release(g + P, 2), "a view comes back whole or not at all");
    assert!(va.release_guarded(g, 4));
}

#[test]
fn the_pages_either_side_of_a_guarded_range_are_guards() {
    let mut va = MmapVa::new();
    let g = va.reserve_guarded(4).expect("g");
    assert!(va.is_guard(g - P), "the page below");
    assert!(va.is_guard(g - 1), "any byte of it");
    assert!(va.is_guard(g + 4 * P), "the page above");
    assert!(va.is_guard(g + 5 * P - 1));
    for i in 0..4 {
        assert!(!va.is_guard(g + i * P), "page {i} of the range itself");
    }
    assert!(!va.is_guard(g - 2 * P) && !va.is_guard(g + 5 * P), "beyond the guards");
}

#[test]
fn a_plain_range_has_no_guards() {
    let mut va = MmapVa::new();
    let a = va.reserve(4).expect("a");
    assert!(!va.is_guard(a + 4 * P), "the heap meets its next piece end to end");
    assert!((0..4).all(|i| !va.is_guard(a + i * P)));
}

#[test]
fn a_released_range_takes_its_guards_with_it() {
    let mut va = MmapVa::new();
    let g = va.reserve_guarded(2).expect("g");
    assert!(va.release(g, 2));
    assert!(!va.is_guard(g - P) && !va.is_guard(g + 2 * P), "free pages, not guards");
    let h = va.reserve(4).expect("reused");
    assert_eq!(h, g - P, "the guards came back as ordinary pages");
    assert!((0..4).all(|i| !va.is_guard(h + i * P)));
}

#[test]
fn neighbouring_guarded_ranges_keep_each_their_own() {
    let mut va = MmapVa::new();
    let a = va.reserve_guarded(2).expect("a");
    let b = va.reserve_guarded(2).expect("b");
    assert_eq!(b, a + 4 * P, "a's upper guard, then b's lower guard");
    assert!(va.is_guard(a + 2 * P) && va.is_guard(b - P));
    assert!(va.release(a, 2));
    assert!(va.is_guard(b - P), "b's own guard stays one when a goes");
    assert!(!va.is_guard(a - P));
}

#[test]
fn only_the_exact_guarded_range_may_be_unmapped() {
    let mut va = MmapVa::new();
    let g = va.reserve_guarded(4).expect("g");
    assert!(!va.cuts_guarded(g, 4), "exactly the range");
    assert!(va.cuts_guarded(g + P, 1), "a page inside");
    assert!(va.cuts_guarded(g, 3), "the range short of its end");
    assert!(va.cuts_guarded(g, 5), "the range and its upper guard");
    assert!(va.cuts_guarded(g - P, 1), "the lower guard alone");
    assert!(va.cuts_guarded(g + 4 * P, 1), "the upper guard alone");
    assert!(va.cuts_guarded(g - P, 6), "the range with both guards");
    assert!(!va.cuts_guarded(g - 2 * P, 1), "the page below the guard");
    assert!(!va.cuts_guarded(g + 5 * P, 1), "the page above the guard");
    assert!(!va.cuts_guarded(u64::MAX - P + 1, 2), "a range that wraps");
}

#[test]
fn plain_ranges_are_never_cut_guarded() {
    let mut va = MmapVa::new();
    let a = va.reserve(8).expect("a");
    assert!(!va.cuts_guarded(a + P, 2));
    let g = va.reserve_guarded(2).expect("g");
    assert!(!va.cuts_guarded(a, 8), "a beside a guarded range");
    assert!(va.cuts_guarded(a, (g - a) / P + 1), "a reaching into g");
    assert!(va.release(g, 2));
    assert!(!va.cuts_guarded(g, 1), "g is gone, and with it its guards");
}
