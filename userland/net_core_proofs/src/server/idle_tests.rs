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
//! A boot with no network card: the serve loop wakes once a second for the
//! probes that would bind a card, polls nothing, and sleeps in between.
//! Counted over a simulated minute against the turn and the wait the loop
//! takes (`run.rs`), with no request arriving.

use core::sync::atomic::AtomicU32;

use super::runner::cadence::{next_wait, note_idle};
use super::turn::{turn, Turn};

/// What one simulated minute of the loop came to.
#[derive(Debug, Default)]
struct Minute {
    wakeups: u32,
    probes: u32,
    polls: u32,
}

/// Run the loop for 60 s of uptime, with `bound` saying whether a link is
/// bound. Each pass takes its turn, then waits the full wait, since no
/// request ends it.
fn a_minute(bound: bool) -> Minute {
    let busy = AtomicU32::new(0);
    let (mut now, mut probed, mut polled) = (0i64, i64::MIN, i64::MIN);
    let mut m = Minute::default();
    while now < 60_000 {
        match turn(now, probed, polled, false, bound) {
            Turn::Probe => (probed, m.probes) = (now, m.probes + 1),
            Turn::Poll => (polled, m.polls) = (now, m.polls + 1),
            Turn::Neither => {}
        }
        now += next_wait(&busy, bound) as i64;
        note_idle(&busy);
        m.wakeups += 1;
    }
    m
}

#[test]
fn with_no_card_the_loop_wakes_once_a_second_and_polls_nothing() {
    let m = a_minute(false);
    assert_eq!(m.polls, 0, "{m:?}");
    assert_eq!(m.probes, 60, "a card started late is still looked for: {m:?}");
    assert!(m.wakeups <= 60, "{m:?}");
}

#[test]
fn with_a_link_bound_the_quiet_loop_keeps_its_wait() {
    let m = a_minute(true);
    assert_eq!(m.wakeups, 1200, "{m:?}");
    assert!(m.polls > 1000, "a bound link is still polled: {m:?}");
}

#[test]
fn a_request_between_probes_wakes_no_poll_without_a_link() {
    assert_eq!(turn(500, 0, i64::MIN, true, false), Turn::Neither);
    assert_eq!(turn(500, 0, i64::MIN, true, true), Turn::Poll);
}
