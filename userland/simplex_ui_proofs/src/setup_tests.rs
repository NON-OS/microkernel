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

//! Setup's choice refuses software installed here: the window stops on it
//! and says so in plain words, asks again only every SETUP_EVERY_MS (an
//! answer the kernel gives at once, with no install behind it), and goes on
//! by itself once the choice allows the core.

use crate::model::says::NOT_ALLOWED;
use crate::model::screen::{screen, Screen};
use crate::model::start::{Phase, Start, EACCES, EBUSY, EVERY_MS, SETUP_EVERY_MS};
use crate::start_tests::launch_at;

#[test]
fn a_launch_setup_refuses_stops_the_window_with_the_reason() {
    let mut s = Start::new();
    launch_at(&mut s, 0, EACCES);
    assert_eq!(s.phase, Phase::Stopped(NOT_ALLOWED));
    assert_eq!(screen(Some(&s)), Screen::Stopped(NOT_ALLOWED));
    assert!(!s.installing, "nothing is being installed");
    assert!(NOT_ALLOWED.contains("Also software installed here"), "{NOT_ALLOWED}");
    assert!(NOT_ALLOWED.contains("starts by itself"), "{NOT_ALLOWED}");
}

#[test]
fn while_setup_refuses_it_asks_once_each_setup_every_ms_and_never_in_between() {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, EACCES);
    let mut asked = 0;
    for now in (at + EVERY_MS..at + 60_000).step_by(EVERY_MS as usize) {
        if s.tick(now).launch.is_some() {
            asked += 1;
            s.launched(EACCES, now);
        }
        assert!(matches!(s.phase, Phase::Stopped(_)), "stopped between asks");
    }
    assert!((11..=12).contains(&asked), "about one ask in {SETUP_EVERY_MS} ms: {asked}");
    assert!(s.again_in(at + 60_000).is_some_and(|ms| ms <= SETUP_EVERY_MS));
}

#[test]
fn once_setup_allows_it_the_window_goes_on_by_itself() {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, EACCES);
    let mut now = at;
    while s.tick(now).launch.is_none() {
        now += EVERY_MS;
    }
    assert!(now - at <= SETUP_EVERY_MS + EVERY_MS, "asked again by itself");
    // The person allowed it: init installs the core now.
    s.launched(EBUSY, now);
    assert!(!s.setup_refuses);
    assert_eq!(screen(Some(&s)), Screen::Installing);
}
