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

use super::memory_rule::{covered, memory};
use super::stolen_rule::{candidate, size, window};

const MIB: u64 = 1 << 20;

fn map(r: &[(u64, u64, u32)]) -> impl Iterator<Item = (u64, u64, bool)> + Clone + '_ {
    r.iter().map(|&(s, e, k)| (s, e, memory(k)))
}

#[test]
fn memory_is_ram_or_reserved_and_never_device_space() {
    for kind in [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 14] {
        assert!(memory(kind), "type {kind}");
    }
    for kind in [8, 11, 12, 13, 15, 0xFFFF_FFFF] {
        assert!(!memory(kind), "type {kind}");
    }
}

#[test]
fn a_range_is_covered_across_touching_regions_in_any_order() {
    let r = [(0x3000, 0x8000, 0), (0x1000, 0x3000, 7)];
    assert!(covered(map(&r), 0x1000, 0x7000));
    assert!(covered(map(&r), 0x2000, 0x2000));
    assert!(!covered(map(&r), 0x1000, 0x7001), "past the end");
    assert!(!covered(map(&r), 0x0FFF, 0x10), "before the start");
}

#[test]
fn a_gap_or_device_space_breaks_cover() {
    let gap = [(0x1000, 0x3000, 7), (0x4000, 0x8000, 7)];
    assert!(!covered(map(&gap), 0x1000, 0x5000));
    let mmio = [(0x1000, 0x3000, 7), (0x3000, 0x8000, 11)];
    assert!(!covered(map(&mmio), 0x1000, 0x5000));
    assert!(!covered(map(&mmio), 0x3000, 0x1000));
}

#[test]
fn an_empty_or_overflowing_range_is_never_covered() {
    let all = [(0, u64::MAX, 7)];
    assert!(!covered(map(&all), 0x1000, 0));
    assert!(!covered(map(&all), u64::MAX - 0x10, 0x20));
    assert!(covered(map(&all), 0, u64::MAX));
}

#[test]
fn only_the_intel_display_at_its_place_has_stolen_memory() {
    assert!(candidate(0x8086, 0x03, 0, 0, 0x10));
    assert!(!candidate(0x1002, 0x03, 0, 0, 0x10));
    assert!(!candidate(0x8086, 0x02, 0, 0, 0x10));
    assert!(!candidate(0x8086, 0x03, 1, 0, 0x10));
    assert!(!candidate(0x8086, 0x03, 0, 1, 0x10));
    assert!(!candidate(0x8086, 0x03, 0, 0, 0x11));
}

#[test]
fn the_size_follows_ggc_in_both_steps() {
    assert_eq!(size(0x0000), 0);
    assert_eq!(size(0x0100), 32 * MIB);
    assert_eq!(size(0x0200 | 0xFF), 64 * MIB, "low byte ignored");
    assert_eq!(size(0xEF00), 0xEF * 32 * MIB);
    assert_eq!(size(0xF000), 4 * MIB);
    assert_eq!(size(0xFE00), 60 * MIB);
}

#[test]
fn the_window_takes_the_wide_base_first_and_refuses_the_empty() {
    // A Tiger Lake part: the 64-bit register holds the base.
    assert_eq!(window(0x9A49, 0x0200, 0, 0x7C80_0001), Some((0x7C80_0000, 64 * MIB)));
    // A Skylake part: only the 32-bit register does.
    assert_eq!(window(0x1912, 0x0100, 0x7B00_0001, 0), Some((0x7B00_0000, 32 * MIB)));
    assert_eq!(window(0x1912, 0x0000, 0x7B00_0000, 0), None, "no size");
    assert_eq!(window(0x1912, 0x0100, 0x000F_FFFF, 0), None, "no base");
    assert_eq!(window(0x1912, 0x0100, 0, u64::MAX), None, "end does not fit");
}

#[test]
fn parts_before_the_eighth_generation_answer_none() {
    for device in [0x0042, 0x0102, 0x0166, 0x0412, 0x0A16, 0x0D26, 0x0F31] {
        assert_eq!(window(device, 0x0100, 0x7B00_0000, 0), None, "{device:#x}");
    }
    for device in [0x1616, 0x1912, 0x5917, 0x3E92, 0x8A52, 0x9A49, 0x4680] {
        assert!(window(device, 0x0100, 0x7B00_0000, 0).is_some(), "{device:#x}");
    }
}
