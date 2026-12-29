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

//! A capsule refused its first heap map asks again at half, down to a
//! least start, rather than end (libc heap/start.rs, used by init.rs):
//! while memory is short every capsule then starts and grows as blocks
//! need it.

use super::start::{after, first_map, LEAST};

const MIB: usize = 1 << 20;
/// A first map of eight MiB, as a capsule asks for one by init_from.
const FLOOR: usize = 8 * MIB;
const INIT: &str = include_str!("../../../libc/src/heap/init.rs");

/// The sizes asked of a map that grants `room` bytes at most.
fn asked(floor: usize, room: usize) -> (Option<usize>, Vec<usize>) {
    let mut tried = Vec::new();
    let got = first_map(floor, |n| {
        tried.push(n);
        (n <= room).then_some(n)
    });
    (got.map(|(_, n)| n), tried)
}

#[test]
fn a_refused_start_is_asked_again_at_half() {
    let (got, tried) = asked(FLOOR, 3 * MIB);
    assert_eq!(got, Some(2 * MIB));
    assert_eq!(tried, [FLOOR, 4 * MIB, 2 * MIB]);
}

#[test]
fn the_start_goes_no_lower_than_the_least() {
    let (got, tried) = asked(FLOOR, LEAST - 1);
    assert_eq!(got, None, "refused at the least, it gives up");
    assert_eq!(tried, [FLOOR, 4 * MIB, 2 * MIB, MIB]);
    assert_eq!(after(3 * MIB / 2), Some(LEAST), "a half below the least asks the least");
    assert_eq!(after(LEAST), None);
    assert_eq!(after(LEAST / 2), None, "a heap smaller than the least is asked once");
}

#[test]
fn a_start_granted_whole_is_asked_once() {
    let (got, tried) = asked(FLOOR, usize::MAX);
    assert_eq!((got, tried.len()), (Some(FLOOR), 1));
    assert_eq!(LEAST, MIB);
}

// Every capsule starts its heap by init or init_sized, both through
// init_from: the first map there is first_map's, not one call.
#[test]
fn every_heap_start_asks_again_when_refused() {
    assert!(INIT.contains("super::start::first_map(floor, span::map)"));
    assert!(!INIT.contains("span::map(floor)"), "one refused call ended the capsule");
    assert!(INIT.contains("init_from(bytes.min(super::growth::FLOOR), bytes)"));
}
