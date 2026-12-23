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

//! The record is one static, so its behaviour is shown in one test, in the
//! order a boot reaches it.

use super::kept::{
    any_blocked, block, block_all_but, blocked, map, own, owner_ranges, Added, MAX_RANGES,
};

#[test]
fn the_record_keeps_blocks_and_one_owner_then_fails_closed_when_full() {
    let disk = (0, 3, 0);
    let display = (0, 0, 0x10);
    let child = (0x1000, 1, 0);
    assert!(!blocked(disk) && !blocked(child) && !any_blocked());
    assert!(matches!(block(disk), Added::Named), "said once");
    assert!(matches!(block(disk), Added::Again), "not said again");
    block(child);
    assert!(any_blocked());
    assert!(blocked(disk) && blocked(child) && !blocked(display));

    assert_eq!(owner_ranges(display).1, 0, "no owner yet");
    assert!(!map(display, 0x7C00_0000, 0x1000), "nothing kept for a function not the owner");
    assert_eq!(owner_ranges(display).1, 0);
    own(display);
    own(disk);
    assert!(map(display, 0x7C00_0000, 0x1000), "the owner's range is kept");
    assert!(!map(display, u64::MAX, 2), "an end that does not fit");
    assert!(!map(disk, 0x1000, 0x1000));
    let (ranges, n) = owner_ranges(display);
    assert_eq!(&ranges[..n], &[(0x7C00_0000, 0x7C00_1000)], "one range, one owner");
    assert_eq!(owner_ranges(disk).1, 0, "a second owner is never recorded");
    let kept: Vec<bool> =
        (1..MAX_RANGES as u64 + 4).map(|i| map(display, i << 20, 0x1000)).collect();
    assert_eq!(kept.iter().filter(|&&k| k).count(), MAX_RANGES - 1, "kept while there is room");
    assert_eq!(owner_ranges(display).1, MAX_RANGES, "the ranges stop at their room");

    assert!(!blocked((0, 9, 0)), "a function never named");
    block_all_but(Some(disk));
    assert!(blocked((0, 9, 0)), "every function off the owner's device, untrusted");
    assert!(!blocked(display), "the owner stays the one set first");
    assert!(!blocked((0, 0, 0x11)), "another function of the owner's device");
    assert!(blocked((0, 0, 0x18)) && blocked((0, 1, 0x10)), "the next device, the next bus");

    let added: Vec<Added> = (0..=255u16).map(|i| block((0x2000 + i, 0, 0))).collect();
    assert!(added[..254].iter().all(|a| matches!(a, Added::Named)));
    assert!(added[254..].iter().all(|a| matches!(a, Added::Full)), "said when the room is full");
    assert!(blocked((0x2000 + 253, 0, 0)), "named");
    assert!(!blocked(display), "but the owner");
}

#[test]
fn the_room_holds_sixteen_rmrrs_and_the_scanout() {
    assert_eq!(MAX_RANGES, 17);
}
