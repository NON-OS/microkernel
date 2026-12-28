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

//! A core the window stopped on is started again by itself, after a wait
//! that doubles with each try up to AGAIN_MAX_MS, and at once when the person
//! asks, which counts the tries from none again. The pane says how long is
//! left until the next try.

use crate::model::start::{Phase, Start};
use crate::model::start_again::{again_words, wait, AGAIN_MAX_MS, AGAIN_MS};
use crate::start_tests::launch_at;

/// A start that stopped, and the first tick after it.
fn stopped() -> (Start, i64) {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, -1);
    assert!(matches!(s.phase, Phase::Stopped(_)));
    s.tick(at + 1);
    (s, at + 1)
}

#[test]
fn a_stopped_core_is_started_again_by_itself_after_a_growing_wait() {
    let (mut s, mut since) = stopped();
    for n in 0..8u8 {
        let w = wait(n);
        assert_eq!(s.again_in(since), Some(w));
        assert!(s.tick(since + w - 1).launch.is_none(), "not before its wait, try {n}");
        assert_eq!(s.tick(since + w).launch, Some(None), "at its wait, try {n}");
        s.launched(-1, since + w);
        assert!(matches!(s.phase, Phase::Stopped(_)));
        since += w + 1;
        s.tick(since);
    }
    assert_eq!(wait(0), AGAIN_MS);
    assert_eq!(wait(1), 2 * AGAIN_MS);
    assert_eq!(wait(9), AGAIN_MAX_MS, "the wait stops growing");
    assert_eq!(wait(u8::MAX), AGAIN_MAX_MS);
}

#[test]
fn asking_starts_it_at_once_and_counts_the_tries_from_none() {
    let (mut s, since) = stopped();
    let w = wait(0);
    s.tick(since + w);
    s.launched(-1, since + w);
    s.tick(since + w + 1);
    assert_eq!(s.again_in(since + w + 1), Some(wait(1)));
    assert!(s.restart());
    assert_eq!(s.tick(since + w + 2).launch, Some(None), "at the next tick");
    s.launched(-1, since + w + 2);
    s.tick(since + w + 3);
    assert_eq!(s.again_in(since + w + 3), Some(wait(0)), "counted from none");
    assert!(!Start::new().restart(), "only a stopped core");
}

#[test]
fn an_endpoint_that_answers_counts_the_tries_from_none() {
    let (mut s, since) = stopped();
    s.tick(since + wait(0));
    s.found();
    s.lost(since + wait(0) + 1);
    for _ in 0..4 {
        s.found();
        s.lost(since + wait(0) + 2);
    }
    let Phase::Stopped(_) = s.phase else { panic!("{:?}", s.phase) };
    s.tick(since + wait(0) + 3);
    assert_eq!(s.again_in(since + wait(0) + 3), Some(wait(0)));
    assert_eq!(Start::new().again_in(0), None, "a start that has not stopped");
}

#[test]
fn the_pane_says_how_long_until_the_next_try() {
    assert_eq!(again_words(0), "trying again now");
    assert_eq!(again_words(30), "trying again by itself in 30 s");
    assert_eq!(again_words(240), "trying again by itself in 4 min");
    assert_eq!(again_words(61 * 15), "trying again by itself in 16 min");
}
