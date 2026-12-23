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

fn map(r: &[(u64, u64, u32)]) -> impl Iterator<Item = (u64, u64, bool)> + Clone + '_ {
    r.iter().map(|&(s, e, k)| (s, e, memory(k)))
}

#[test]
fn only_reserved_and_nvs_memory_take_a_scanout() {
    for kind in [0, 10] {
        assert!(memory(kind), "type {kind}");
    }
    for kind in [1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 0xFFFF_FFFF] {
        assert!(!memory(kind), "type {kind}: usable RAM, device space or other");
    }
}

#[test]
fn a_range_is_covered_across_touching_regions_in_any_order() {
    let r = [(0x3000, 0x8000, 0), (0x1000, 0x3000, 10)];
    assert!(covered(map(&r), 0x1000, 0x7000));
    assert!(covered(map(&r), 0x2000, 0x2000));
    assert!(!covered(map(&r), 0x1000, 0x7001), "past the end");
    assert!(!covered(map(&r), 0x0FFF, 0x10), "before the start");
}

#[test]
fn a_gap_usable_ram_or_device_space_breaks_cover() {
    let gap = [(0x1000, 0x3000, 0), (0x4000, 0x8000, 0)];
    assert!(!covered(map(&gap), 0x1000, 0x5000));
    for kind in [7, 11] {
        let r = [(0x1000, 0x3000, 0), (0x3000, 0x8000, kind)];
        assert!(!covered(map(&r), 0x1000, 0x5000), "type {kind}");
        assert!(!covered(map(&r), 0x3000, 0x1000), "type {kind}");
    }
}

#[test]
fn an_empty_or_overflowing_range_is_never_covered() {
    let all = [(0, u64::MAX, 0)];
    assert!(!covered(map(&all), 0x1000, 0));
    assert!(!covered(map(&all), u64::MAX - 0x10, 0x20));
    assert!(covered(map(&all), 0, u64::MAX));
}
