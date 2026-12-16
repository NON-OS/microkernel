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

//! The window against the loop of the audit, a claim one-page read mapped and
//! unmapped over and over, and against a model over a long sequence of maps
//! and unmaps: no live range overlaps another or leaves the window, and a
//! window given back whole is whole again.

use super::va_ranges::VaRanges;

const BASE: u64 = 0xFFFF_FF00_0000_0000;
const PAGE: u64 = 4096;
/// The window of the kernel: 512 MiB.
const SIZE: u64 = 512 << 20;

#[test]
fn the_audits_loop_of_one_page_maps_never_runs_the_window_out() {
    let mut w = VaRanges::new(BASE, BASE + SIZE);
    for round in 0..(SIZE / PAGE) * 4 {
        let at = w.take(PAGE).unwrap_or_else(|| panic!("exhausted at round {round}"));
        assert_eq!(at, BASE, "the one page is the first page again");
        w.give(at, PAGE);
    }
}

#[test]
fn a_long_sequence_keeps_the_ranges_apart_and_in_the_window() {
    let mut w = VaRanges::new(BASE, BASE + 64 * PAGE);
    let mut live: Vec<(u64, u64)> = Vec::new();
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..200_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let pick = (seed >> 33) as usize;
        if !pick.is_multiple_of(3) || live.is_empty() {
            let size = ((pick >> 4) % 6 + 1) as u64 * PAGE;
            if let Some(at) = w.take(size) {
                assert!(at >= BASE && at + size <= BASE + 64 * PAGE, "{at:#x}+{size:#x}");
                assert!(
                    live.iter().all(|&(b, s)| at + size <= b || b + s <= at),
                    "overlap at {at:#x}"
                );
                live.push((at, size));
            } else {
                let held: u64 = live.iter().map(|&(_, s)| s).sum();
                assert!(held + size > 64 * PAGE || held > 0, "refused with the window empty");
            }
        } else {
            let (at, size) = live.swap_remove(pick % live.len());
            w.give(at, size);
        }
    }
    for (at, size) in live.drain(..) {
        w.give(at, size);
    }
    assert_eq!(w.take(64 * PAGE), Some(BASE), "given back whole, the window is whole");
}

#[test]
fn the_manager_takes_from_the_window_and_gives_back_what_it_unmapped() {
    let init = include_str!("../../../../src/memory/mmio/manager/core/init.rs");
    let map = include_str!("../../../../src/memory/mmio/manager/core/map.rs");
    assert!(init.contains("self.ranges.take(aligned_size)"));
    let unmap = &map[map.find("pub fn unmap_region(").expect("unmap_region")..];
    let last = unmap.find("self.unmap_page(page_va)?;").expect("the pages");
    let back =
        unmap.find("self.ranges.give(va.as_u64(), region.size as u64);").expect("given back");
    assert!(last < back, "a range goes back only once its pages are unmapped");
}
