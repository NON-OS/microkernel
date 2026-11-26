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

use super::runs::{Runs, ROOM};

#[test]
fn touching_and_overlapping_regions_merge_and_ends_are_exclusive() {
    let mut r = Runs::EMPTY;
    for (s, e) in [(0x1000, 0x9F000), (0x10_0000, 0x7B80_0000), (0x7B80_0000, 0x7B90_0000)] {
        r.add(s, e);
    }
    r.add(0x7000_0000, 0x7100_0000);
    assert_eq!(&r.runs[..r.len], &[(0x1000, 0x9F000), (0x10_0000, 0x7B90_0000)]);
    assert!(!r.touches(0x9F000, 0x10_0000), "the gap between runs");
    assert!(r.touches(0x9E000, 0x9F001) && r.touches(0x7B8F_F000, 0x7C00_0000));
    assert!(!r.touches(0x7B90_0000, 0x7F80_0000), "the first byte past a run");
    r.add(0x2000, 0x1000);
    assert_eq!(r.len, 2, "an empty or inverted region adds nothing");
}

#[test]
fn past_the_room_kept_every_region_touches() {
    let mut r = Runs::EMPTY;
    for i in 0..ROOM as u64 {
        r.add(i * 0x2000, i * 0x2000 + 0x1000);
    }
    assert!(!r.full && !r.touches(0x1000, 0x2000));
    r.add(ROOM as u64 * 0x2000, ROOM as u64 * 0x2000 + 0x1000);
    assert!(r.full && r.touches(u64::MAX - 1, u64::MAX), "unknown reads as touching");
}

#[test]
fn a_range_is_ram_only_when_one_run_holds_all_of_it() {
    let mut r = Runs::EMPTY;
    for (s, e) in [(0x1000, 0x9F000), (0x10_0000, 0x7B80_0000)] {
        r.add(s, e);
    }
    assert!(r.covers(0x10_0000, 0x10_1000), "a page at a run's start");
    assert!(r.covers(0x7B7F_F000, 0x7B80_0000), "the last page of a run");
    assert!(r.covers(0x20_0000, 0x40_0000), "a 2 MiB page inside a run");
    assert!(!r.covers(0x9F000, 0xA0000), "a page in the gap, as the VGA window is");
    assert!(!r.covers(0x9E000, 0xA0000), "a range that runs off a run's end");
    assert!(!r.covers(0xFEE0_0000, 0xFEE0_1000), "an MMIO page above RAM");
    assert!(!r.covers(0x7B80_0000, 0x7B80_1000), "the first page past a run");
    assert!(!r.covers(0x5000, 0x5000), "an empty range is no page at all");
    assert!(!r.covers(0x6000, 0x5000), "an inverted range");
}

#[test]
fn past_the_room_kept_every_range_is_taken_as_ram() {
    let mut r = Runs::EMPTY;
    for i in 0..=ROOM as u64 {
        r.add(i * 0x2000, i * 0x2000 + 0x1000);
    }
    assert!(r.full);
    assert!(r.covers(u64::MAX - 0x1000, u64::MAX), "unknown is not refused: copies keep working");
}

/// The walk asks before it hands a leaf to a copy: every leaf, 4 KiB and
/// block, goes through `leaf_in_directmap`, and it refuses one the kept RAM
/// does not cover.
#[test]
fn the_usercopy_walk_refuses_a_leaf_that_is_not_ram() {
    let bounds = include_str!("../../../../src/usercopy/walk/bounds.rs");
    let gate = bounds.find("pub(super) fn leaf_in_directmap").expect("leaf_in_directmap");
    let body = &bounds[gate..];
    let ask = body.find("covers_ram(leaf.phys_base, leaf.phys_base + leaf.size)").expect("the RAM question");
    let refuse = body.find("return Err(UsercopyError::NotMemory)").expect("the refusal");
    let pass = body.find("Ok(leaf)").expect("the pass");
    assert!(ask < refuse && refuse < pass, "asked and refused before the leaf is passed on");
    let step = include_str!("../../../../src/usercopy/walk/step.rs");
    let levels = include_str!("../../../../src/usercopy/walk/levels.rs");
    for (name, src) in [("step.rs", step), ("levels.rs", levels)] {
        assert_eq!(src.matches("UserLeaf {").count(), src.matches("leaf_in_directmap(UserLeaf {").count(),
            "{name}: every leaf built goes through leaf_in_directmap");
    }
    let kept = include_str!("../../../../src/memory/phys/usable_kept.rs");
    assert!(kept.contains("kept.len == 0 || kept.covers(start, end)"));
}
