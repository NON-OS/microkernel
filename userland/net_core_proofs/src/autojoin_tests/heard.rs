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

//! A rejoin waiting out its back-off looks every `LINK_EVERY_MS` at what the
//! background scan heard; the network heard again is joined at once, so an
//! access point back after any wait is joined within 30 seconds. Hearing it
//! brings a pass forward once a back-off at most, so a network heard but not
//! joinable is never tried faster than the back-off.

use super::rejoin::{lost_at, unheard};
use crate::autojoin_machine::{Due, Step, JOIN_WATCH_MS, LINK_EVERY_MS, WATCH_EVERY_MS};

/// The access point is back from `back_at`: the ticks of a second look at
/// the background scan when due and, once it is back, hear it. The time the
/// pass comes due.
fn heard_from(m: &mut crate::autojoin_machine::Machine, from: i64, back_at: i64) -> i64 {
    (from..)
        .step_by(1_000)
        .find(|&t| {
            if m.hear_due(t) {
                m.heard_looked(t);
                if t >= back_at {
                    m.heard_again(t);
                }
            }
            m.due(t) == Due::Attempt
        })
        .unwrap()
}

#[test]
fn a_network_back_late_is_joined_within_thirty_seconds() {
    for back_after in [5_000, 40_000, 130_000, 600_000, 3_600_000] {
        let mut m = lost_at(0);
        // Passes that heard nothing until the access point is back.
        let mut t = 0;
        while (t..).find(|&n| m.due(n) == Due::Attempt).unwrap() < back_after {
            let (_, last) = unheard(&mut m, t, 1);
            t = last;
        }
        let due = heard_from(&mut m, t, back_after);
        assert!(due - back_after <= LINK_EVERY_MS, "heard and tried at once: {back_after}");
        m.after_attempt(due, Step::Started(1));
        let joined = due + WATCH_EVERY_MS;
        assert_eq!(m.after_watch(joined, Some(true)), Some((1, true)));
        assert!(joined - back_after <= 30_000, "joined within 30 s of its return: {back_after}");
        const { assert!(LINK_EVERY_MS + JOIN_WATCH_MS <= 30_000, "even a join watched to its end") };
    }
}

#[test]
fn a_network_heard_but_not_joinable_is_not_tried_faster_than_the_back_off() {
    let mut m = lost_at(0);
    let (_, mut t) = unheard(&mut m, 0, 6);
    let mut passes = Vec::new();
    for _ in 0..12 {
        // Heard on every look, yet each pass finds it not in range.
        t = heard_from(&mut m, t + 1, 0);
        passes.push(t);
        m.after_attempt(t, Step::NoneInRange);
    }
    for w in passes.windows(3) {
        assert!(w[2] - w[0] >= 60_000, "two passes a minute at most: {w:?}");
    }
    assert!(passes.windows(2).all(|w| w[1] - w[0] >= LINK_EVERY_MS), "{passes:?}");
}

#[test]
fn nothing_is_looked_at_while_a_join_runs_or_once_the_rejoin_ends() {
    let mut m = lost_at(0);
    let t = (0..).find(|&n| m.due(n) == Due::Attempt).unwrap();
    m.after_attempt(t, Step::Started(1));
    assert!(!m.hear_due(t + LINK_EVERY_MS), "the join is being watched");
    assert!(!m.heard_again(t + LINK_EVERY_MS));
    assert_eq!(m.after_watch(t + WATCH_EVERY_MS, Some(true)), Some((1, true)));
    assert!(!m.hear_due(i64::MAX / 2) && !m.heard_again(i64::MAX / 2), "joined: done");
}
