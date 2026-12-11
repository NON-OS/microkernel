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

//! the heap growth of libc under load: threads that exhaust the heap at once all
//! wait for the one growing it, so a null means the cap is reached and never
//! a race lost; and a block larger than a piece, mapped as pieces that meet,
//! or a null with nothing taken when they do not.

use std::sync::Barrier;

use super::growth::{need, STEP_MAX};
use super::growth_tests::{heap, serial, take};
use crate::mem::{from_now, maps};
use core::alloc::Layout;

const KIB: usize = 1 << 10;
const MIB: usize = 1 << 20;

#[test]
fn racing_threads_stop_only_where_the_cap_leaves_no_room() {
    let _s = serial();
    let (floor, cap, block) = (64 * KIB, 64 * MIB, 96 * KIB);
    let room_for = need(Layout::from_size_align(block, 16).unwrap()).next_multiple_of(4096);
    for round in 0..10 {
        let h = heap(floor, cap);
        let start = Barrier::new(4);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    start.wait();
                    while !take(h, block).is_null() {}
                    // A refusal saw too little room; mapping only grows, so it still is.
                    let mapped = floor + maps().iter().sum::<usize>();
                    assert!(mapped <= cap, "round {round}: {mapped} past the cap");
                    assert!(cap - mapped < room_for, "round {round}: a null with room left");
                });
            }
        });
        assert!(maps().len() > 2, "round {round}: grown in steps, so threads met a grower");
    }
}

#[test]
fn a_block_larger_than_a_piece_takes_pieces_that_meet() {
    let _s = serial();
    let h = heap(64 * KIB, 256 * MIB);
    let big = take(h, 100 * MIB);
    assert!(!big.is_null());
    assert_eq!(maps(), vec![STEP_MAX, 100 * MIB + 4 * KIB - STEP_MAX], "two pieces, end to end");
    // SAFETY: the block is 100 MiB the heap handed out.
    unsafe { big.add(100 * MIB - 1).write(1) };
}

#[test]
fn a_block_whose_pieces_do_not_meet_is_a_null_with_nothing_taken() {
    let _s = serial();
    let h = heap(64 * KIB, 256 * MIB);
    from_now(None, Some(2));
    assert!(take(h, 100 * MIB).is_null());
    assert_eq!(maps().len(), 2, "the second piece landed apart and was given back");
    assert!(!take(h, 16 * KIB).is_null(), "the floor still serves");
}
