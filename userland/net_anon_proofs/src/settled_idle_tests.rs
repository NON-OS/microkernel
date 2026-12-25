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

//! Tor up with nothing to do looks once a second instead of every 200 ms.
//! Over a simulated settled minute the loop wakes sixty times, not three
//! hundred; anything opening or in flight keeps the wait it had; and the
//! loop and its rule of being settled are held to the conditions that
//! make waiting safe.

use crate::settled_idle::{wait, SETTLED_MS};

/// The serve loop's waits (capsule_net_anon server/idle.rs).
const IDLE_MS: u64 = 200;
const BUSY_MS: u64 = 5;

fn source(rel: &str) -> String {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_net_anon/src/");
    std::fs::read_to_string(format!("{root}{rel}")).expect(rel)
}

/// The wakeups over `secs` of a settled loop that no request reaches.
fn settled_minute(secs: u64, lengthened: bool) -> u32 {
    let (mut now_ms, mut wakes) = (0u64, 0u32);
    while now_ms < secs * 1000 {
        now_ms += if lengthened { wait(true, IDLE_MS) } else { IDLE_MS };
        wakes += 1;
    }
    wakes
}

#[test]
fn a_settled_minute_wakes_sixty_times_not_three_hundred() {
    assert_eq!(settled_minute(60, false), 300);
    assert_eq!(settled_minute(60, true), 60);
    const { assert!(SETTLED_MS <= 1_000, "a relay cell waits at most a second unread") };
}

#[test]
fn anything_opening_or_in_flight_keeps_its_wait() {
    assert_eq!(wait(false, IDLE_MS), IDLE_MS);
    assert_eq!(wait(false, BUSY_MS), BUSY_MS);
    let idle = source("server/idle.rs");
    assert!(idle.contains(&format!("pub const IDLE_MS: u64 = {IDLE_MS};")));
    assert!(idle.contains(&format!("pub const BUSY_MS: u64 = {BUSY_MS};")));
}

/* The loop asks the rule, and the cold rule still has the last word: cold
 * and settled cannot both hold, as settled needs a link. */
#[test]
fn the_loop_waits_as_the_rule_says_and_cold_comes_after() {
    let idle = source("server/idle.rs");
    let at = idle.find("pub fn loop_wait_ms(").expect("loop_wait_ms");
    let body = &idle[at..at + idle[at..].find("\n}\n").expect("end")];
    let settled = body.find("settled_idle::wait(settled(state, now_ms / 1000), wait_ms(state))");
    let cold = body.find("cold_idle::wait(cold, now_ms, state.retry_after, idle)");
    assert!(settled.is_some() && cold.is_some() && settled < cold, "{body}");
    assert!(body.contains("&& state.link.is_none()"), "cold needs no link");
    let due = &idle[idle.find("pub fn idle_due(").expect("idle_due")..];
    assert!(due.contains(">= wait_ms(state) as i64"), "a request still finds the idle work due");
}

/* Settled is every one of these, so a link opening, a circuit building or
 * wanted, a stream or lookup, or a directory fetch each keeps the short
 * wait. */
#[test]
fn settled_is_up_with_nothing_wanted_and_nothing_moving() {
    let rule = source("manager/settled.rs");
    let at = rule.find("pub fn settled(").expect("settled");
    let body = &rule[at..at + rule[at..].find("\n}\n").expect("end")];
    for part in [
        "state.bootstrap == Bootstrap::Ready",
        "!state.refreshing",
        "state.dir.job.is_none()",
        "state.link.is_some()",
        "state.onion.is_empty()",
        "state.streams.iter().all(|s| matches!(s.stage, StreamStage::Ended(_)))",
        "!state.circuits.iter().any(|c| c.stage == CircuitStage::Handshaking)",
        "super::circuit_start::start(state, now, false).is_none()",
    ] {
        assert!(body.contains(part), "{part}");
    }
    assert_eq!(body.matches("&&").count(), 7, "and nothing looser:\n{body}");
}
