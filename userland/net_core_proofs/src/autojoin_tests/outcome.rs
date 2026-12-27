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

//! How a pass's outcome moves autojoin on, and what leaves it alone.

use crate::autojoin_machine::{
    Due, Machine, Step, EMPTY_PASSES_MAX, NOT_YET_MS, RESCAN_MS, REST_MAX_MS,
};

#[test]
fn an_answered_join_ends_or_moves_on() {
    let mut m = Machine::new();
    m.after_attempt(0, Step::Answered { index: 2, joined: false });
    assert_eq!(m.tried(), 0b100);
    assert_eq!(m.due(NOT_YET_MS), Due::Attempt);
    m.after_attempt(NOT_YET_MS, Step::Answered { index: 0, joined: true });
    assert!(m.done());
}

/// Each pass that rests: the wait to the next pass.
fn rests(m: &mut Machine, step: Step, passes: u32) -> Vec<i64> {
    let mut t = 0;
    let mut waits = Vec::new();
    for _ in 0..passes {
        assert_eq!(m.due(t), Due::Attempt);
        m.after_attempt(t, step);
        assert!(!m.done(), "a rest never ends the boot's join");
        assert!(m.resting());
        let next = (t..=t + REST_MAX_MS)
            .find(|&n| m.due(n) == Due::Attempt)
            .expect("a pass is due within the longest rest");
        waits.push(next - t);
        t = next;
    }
    waits
}

#[test]
fn nothing_in_range_rescans_with_a_growing_wait_without_end() {
    let mut m = Machine::new();
    let waits = rests(&mut m, Step::NoneInRange, 40);
    assert_eq!(waits[..4], [RESCAN_MS, RESCAN_MS * 2, RESCAN_MS * 4, RESCAN_MS * 8]);
    assert!(waits.windows(2).all(|w| w[1] >= w[0]), "the wait never shrinks");
    assert!(waits.iter().all(|&w| w <= REST_MAX_MS), "and is bounded");
    assert_eq!(*waits.last().unwrap(), REST_MAX_MS);
}

#[test]
fn the_line_for_nothing_in_range_is_said_once() {
    let mut m = Machine::new();
    let mut said = 0;
    let mut t = 0;
    for _ in 0..3 * u32::from(EMPTY_PASSES_MAX) {
        t = (t..).step_by(500).find(|&n| m.due(n) == Due::Attempt).unwrap();
        m.after_attempt(t, Step::NoneInRange);
        said += u32::from(m.say_rest());
    }
    assert_eq!(said, 1);
}

#[test]
fn saved_networks_not_read_are_read_again_with_a_growing_wait() {
    let mut m = Machine::new();
    let waits = rests(&mut m, Step::Unread, 12);
    assert_eq!(waits[0], RESCAN_MS);
    assert_eq!(*waits.last().unwrap(), REST_MAX_MS);
    // Read at last: the network in range is joined.
    let t: i64 = waits.iter().sum();
    m.after_attempt(t, Step::Answered { index: 0, joined: true });
    assert!(m.done() && !m.resting());
}

#[test]
fn a_join_handed_on_ends_the_rest() {
    let mut m = Machine::new();
    rests(&mut m, Step::NoneInRange, 5);
    m.after_attempt(1_000_000, Step::Answered { index: 1, joined: false });
    assert!(!m.resting());
    m.after_attempt(1_000_000 + NOT_YET_MS, Step::NoneInRange);
    assert_eq!(m.due(1_000_000 + NOT_YET_MS + RESCAN_MS), Due::Attempt, "the wait starts over");
}

#[test]
fn a_bound_link_is_left_alone() {
    let mut m = Machine::new();
    m.bound(0);
    assert_eq!(m.due(NOT_YET_MS - 1), Due::Nothing);
    assert_eq!(m.due(NOT_YET_MS), Due::Attempt);
    assert_eq!(m.tried(), 0);
}

#[test]
fn a_watch_outside_a_join_changes_nothing() {
    let mut m = Machine::new();
    assert_eq!(m.after_watch(0, Some(true)), None);
    assert!(!m.done());
}
