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

//! A heap starts at one MiB and each growth doubles what is mapped (libc
//! heap/growth.rs FLOOR and `step`): one, two, four, eight, then sixteen.
//! A capsule that uses less than eight MiB maps less than the old eight MiB
//! start, and one that uses more maps no more than before. Before is a heap
//! started at eight MiB, which grows as every heap grew then: past the
//! floor a step is what is mapped, whatever the floor.

use super::growth::FLOOR;
use super::growth_tests::{heap, serial, take};
use crate::mem::maps;

const KIB: usize = 1 << 10;
const MIB: usize = 1 << 20;
const CAP: usize = 256 * MIB;
/// The start every heap had before.
const BEFORE: usize = 8 * MIB;

/// What a heap started at `start` has mapped once a program holds `need`
/// bytes in blocks of 64 KiB.
fn mapped_for(start: usize, need: usize) -> usize {
    let h = heap(start, CAP);
    let mut held = 0;
    while held < need {
        assert!(!take(h, 64 * KIB).is_null(), "{held} of {need}");
        held += 64 * KIB;
    }
    start + maps().iter().sum::<usize>()
}

/// The need, what it mapped before, and what it maps now.
const NEEDS: [(usize, usize, usize); 6] = [
    (MIB / 2, 8 * MIB, MIB),
    (3 * MIB / 2, 8 * MIB, 2 * MIB),
    (3 * MIB, 8 * MIB, 4 * MIB),
    (6 * MIB, 8 * MIB, 8 * MIB),
    (9 * MIB, 16 * MIB, 16 * MIB),
    (20 * MIB, 32 * MIB, 32 * MIB),
];

#[test]
fn the_heap_starts_at_one_mib() {
    assert_eq!(FLOOR, MIB);
}

#[test]
fn what_each_need_mapped_before_and_maps_now() {
    let _s = serial();
    for (need, before, now) in NEEDS {
        assert_eq!(mapped_for(BEFORE, need), before, "before, {need} bytes");
        assert_eq!(mapped_for(FLOOR, need), now, "now, {need} bytes");
    }
}

#[test]
fn no_need_maps_more_than_before() {
    let _s = serial();
    for need in (1..=40).map(|n| n * MIB / 2) {
        assert!(mapped_for(FLOOR, need) <= mapped_for(BEFORE, need), "{need} bytes");
    }
}

#[test]
fn each_growth_doubles_what_is_mapped() {
    let _s = serial();
    let _ = mapped_for(FLOOR, 20 * MIB);
    assert_eq!(maps(), [MIB, 2 * MIB, 4 * MIB, 8 * MIB, 16 * MIB]);
}

/// A heap bound to steps of 4 MiB (growth.rs set_step_max, as vfs sizes it to
/// the machine) maps within a step of what it holds through the real growth
/// path, where steps doubling past 4 MiB map up to twice as much.
#[test]
fn a_bounded_heap_grows_by_its_bound_through_the_allocator() {
    use super::growth::{set_step_max, STEP_MAX};
    let _s = serial();
    let need = 18 * MIB;
    let free = mapped_for(FLOOR, need);
    set_step_max(4 * MIB);
    let bounded = mapped_for(FLOOR, need);
    set_step_max(STEP_MAX);
    assert_eq!(free, 32 * MIB, "doubling: 1, 2, 4, 8, 16, 32");
    assert_eq!(bounded, 20 * MIB, "1, 2, 4, then 4 a step");
    assert!(bounded - need < 4 * MIB);
}
