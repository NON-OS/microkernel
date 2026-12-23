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
//! A growth the kernel refuses whole is made of a smaller piece, and a heap
//! that refuses a block says so in one line: the size, what is used and
//! mapped of the cap, the largest block still free, and why it did not grow.

use super::growth_tests::{heap, serial, take};
use crate::mem::{longest, maps};
use crate::slice::bytes::said;

const MIB: usize = 1 << 20;

#[test]
fn a_step_the_kernel_refuses_whole_is_made_of_a_smaller_piece() {
    let _s = serial();
    let _ = said();
    let h = heap(8 * MIB, 128 * MIB);
    while !take(h, 512 << 10).is_null() && maps().is_empty() {}
    let grew = maps();
    assert!(!grew.is_empty(), "the floor filled and the heap grew");
    longest(Some(4 * MIB));
    let before = maps().len();
    let mut got = 0;
    while got < 40 && !take(h, MIB).is_null() {
        got += 1;
    }
    longest(None);
    assert_eq!(got, 40, "a MiB block was refused with the cap far off: {:?}", maps());
    let tried = &maps()[before..];
    assert!(tried.iter().any(|&m| m > 4 * MIB), "a whole step was asked first: {tried:?}");
    assert!(tried.iter().any(|&m| m <= 4 * MIB), "and a smaller piece taken: {tried:?}");
    assert!(said().iter().all(|l| !l.contains("[HEAP] refused")), "nothing refused");
}

#[test]
fn a_block_past_the_cap_is_refused_and_said() {
    let _s = serial();
    let h = heap(8 * MIB, 16 * MIB);
    let _ = said();
    assert!(take(h, 32 * MIB).is_null(), "a block past the cap");
    let lines = said();
    let line = lines.iter().find(|l| l.contains("[HEAP] refused")).expect("the refusal said");
    assert!(line.starts_with("[HEAP] refused 33554432 B: used_kb="), "{line}");
    assert!(line.contains(" mapped_kb=8192 cap_kb=16384 "), "{line}");
    assert!(line.ends_with("grow=Cap\n"), "{line}");
    let free: usize =
        line.split("largest_free_kb=").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    assert!(free >= 7 * 1024, "the free block of the floor is named: {line}");
}

#[test]
fn a_kernel_that_gives_nothing_is_named() {
    let _s = serial();
    let h = heap(8 * MIB, 128 * MIB);
    let _ = said();
    crate::mem::from_now(Some(1), None);
    assert!(take(h, 12 * MIB).is_null(), "no range mapped");
    let lines = said();
    let line = lines.iter().find(|l| l.contains("[HEAP] refused")).expect("the refusal said");
    assert!(line.ends_with("grow=Kernel\n"), "{line}");
}
