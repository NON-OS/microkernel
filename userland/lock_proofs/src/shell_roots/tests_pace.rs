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

//! The rounds: one at once, then every round time, and further apart
//! while a service gives no answer, so the frame loop is not held up.

use super::pace::{Pace, ROUND_MAX_MS, ROUND_MS};
use super::standing::Roots;

#[test]
fn a_round_is_due_at_once_and_then_every_round_time() {
    let mut pace = Pace::default();
    assert!(pace.due(50), "the first round waited");
    assert!(!pace.due(50 + ROUND_MS - 1));
    assert!(pace.due(50 + ROUND_MS));
    assert!(!pace.due(51 + ROUND_MS));
    assert_eq!((ROUND_MS, ROUND_MAX_MS), (2000, 8000));
    // The boot holds one pace for the hand-over and the asks after it.
    let mut roots = Roots::default();
    assert!(roots.pace().due(0) && !roots.pace().due(1));
}

#[test]
fn a_service_with_no_answer_is_asked_less_often_up_to_a_bound() {
    let mut pace = Pace::default();
    let mut now = 0;
    assert!(pace.due(now));
    for wait in [4000, 8000, 8000, 8000] {
        pace.quiet();
        assert!(!pace.due(now + wait - 1), "asked again within {wait} ms");
        now += wait;
        assert!(pace.due(now), "not asked after {wait} ms");
    }
}

#[test]
fn an_answer_brings_the_rounds_back() {
    let mut pace = Pace::default();
    assert!(pace.due(0));
    pace.quiet();
    pace.quiet();
    pace.heard();
    assert!(pace.due(ROUND_MS));
    // A store that answers but has not settled is not a quiet one.
    pace.heard();
    assert!(pace.due(2 * ROUND_MS));
}
