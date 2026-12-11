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

//! The mmap allocator against the device windows of the broker (NKA-2026-041).
//! Both lie inside its window, and its cursor walked into them: a range
//! handed out there was one teardown and scrub took for a device by its
//! address, so its frames were never zeroed or freed. Every size, from below
//! the start of each window, is now placed past it.

use super::mmap_va::MmapVa;

const P: u64 = 4096;
const BASE: u64 = 0x0000_8000_0000;
const WINDOWS: [(u64, u64); 2] = [
    (0x0000_0080_0000_0000, 0x0000_0090_0000_0000),
    (0x0000_00A0_0000_0000, 0x0000_00B0_0000_0000),
];

fn touches(base: u64, pages: u64) -> bool {
    let end = base + pages * P;
    WINDOWS.iter().any(|&(lo, hi)| base < hi && end > lo)
}

/// An allocator whose cursor stands `before` bytes below `at`, walked there
/// past every window under `at`, each filler landing where it should.
fn standing(at: u64, before: u64) -> MmapVa {
    let mut va = MmapVa::new();
    let mut cursor = BASE;
    for &(lo, hi) in WINDOWS.iter().filter(|w| w.1 <= at) {
        assert_eq!(va.reserve((lo - cursor) / P), Some(cursor));
        cursor = hi;
    }
    if at - before > cursor {
        assert_eq!(va.reserve((at - before - cursor) / P), Some(cursor), "the filler to {at:#x}");
    }
    va
}

#[test]
fn no_size_from_any_cursor_near_a_window_lands_in_it() {
    for &(lo, hi) in &WINDOWS {
        for before in [0, P, 2 * P, 17 * P, 256 * P] {
            for pages in [1, 2, 3, 16, 17, 255, 256, 4096] {
                let mut va = standing(lo, before);
                let got = va.reserve(pages).expect("room past the window");
                assert!(!touches(got, pages), "{pages} pages {before:#x} below {lo:#x}: {got:#x}");
                let fits = pages * P <= before;
                assert_eq!(got, if fits { lo - before } else { hi.max(got) }, "{pages} pages");
            }
        }
    }
}

#[test]
fn a_guarded_range_steps_past_a_window_with_its_guards() {
    let (lo, _) = WINDOWS[1];
    let mut va = standing(lo, P);
    let got = va.reserve_guarded(4).expect("room");
    assert!(!touches(got - P, 6), "{got:#x}");
}
