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

//! The first rounds yield; past them a machine of one CPU sleeps at once, as
//! it always did, and one of more CPUs yields for SPIN_NS from the request.
//! A model of the wait, the reply landing at every point of every round,
//! shows a reply is never missed: a yield looks again, and a sleep ends at
//! the reply's wake (the wake mark read before the look).

use super::rule::{sleeps, SPIN_NS};

const FAST: u32 = 64;

const WAIT: &str = include_str!("../../../../src/services/lifecycle/reply_wait.rs");
const REST: &str = include_str!("../../../../src/services/lifecycle/reply_rest.rs");
const TRIP: &str = include_str!("../../../../src/services/lifecycle/transport/round_trip.rs");

#[test]
fn the_first_rounds_yield_on_any_machine() {
    for round in 0..FAST {
        for cpus in [false, true] {
            assert!(!sleeps(round, FAST, u64::MAX, cpus), "round {round}");
        }
    }
}

#[test]
fn one_cpu_sleeps_past_the_first_rounds_as_it_always_did() {
    for waited in [0, 1, SPIN_NS - 1, SPIN_NS, 10 * SPIN_NS] {
        assert!(sleeps(FAST, FAST, waited, false), "waited {waited}");
    }
}

#[test]
fn more_cpus_yield_for_the_spin_and_sleep_from_it_on() {
    assert!(!sleeps(FAST, FAST, 0, true));
    assert!(!sleeps(FAST + 500, FAST, SPIN_NS - 1, true));
    assert!(sleeps(FAST, FAST, SPIN_NS, true));
    assert!(sleeps(FAST + 1, FAST, u64::MAX, true));
    assert_eq!(SPIN_NS, 50_000);
}

/// The wait as round_trip runs it: each round reads the wake mark, then
/// looks for the reply, then yields or sleeps. A sleep returns at once when
/// a wake came since its mark, or else lasts a tick. The reply lands at
/// `land`, in ns, and wakes the caller; a round of yield takes `yield_ns`,
/// a tick 1 ms. How long the caller took to see the reply.
fn seen_after(land: u64, yield_ns: u64, other_cpus: bool) -> u64 {
    const TICK_NS: u64 = 1_000_000;
    let (mut now, mut wakes) = (0u64, 0u64);
    for round in 0..50_000u32 {
        if now >= land && wakes == 0 {
            wakes = 1;
        }
        let mark = wakes;
        if now >= land {
            return now - land;
        }
        if sleeps(round, FAST, now, other_cpus) {
            // A wake since the mark ends the sleep; a reply landing during it
            // ends it where it lands.
            let end = now + TICK_NS;
            now = if wakes != mark {
                now
            } else if land < end {
                land
            } else {
                end
            };
        } else {
            now += yield_ns;
        }
    }
    panic!("the reply landing at {land} was never seen");
}

#[test]
fn no_reply_is_lost_wherever_it_lands() {
    for other_cpus in [false, true] {
        for yield_ns in [100, 1_000, 20_000] {
            for land in (0..3_000_000).step_by(997) {
                let late = seen_after(land, yield_ns, other_cpus);
                assert!(late <= yield_ns, "landing at {land} seen {late} ns late");
            }
        }
    }
}

#[test]
fn the_wait_takes_its_mark_before_it_looks_and_sleeps_on_it() {
    let mark_at = TRIP.find("let mark = super::super::reply_wait::wake_mark();").expect("the mark");
    let look_at = TRIP
        .find("if let Some(reply) = nonos_inbox::try_dequeue_existing(reply_inbox)")
        .expect("the look");
    assert!(mark_at < look_at, "the mark is read before the look");
    assert!(TRIP.contains("let started_ns = crate::time::monotonic_ns();"));
    assert!(TRIP.contains("reply_wait::pause(round, started_ms, started_ns, mark)"));
    assert!(WAIT.contains("rest_as(sleeps(round, FAST_ROUNDS, waited_ns, other_cpus), mark);"));
    assert!(REST.contains("crate::sched::sleep_until_unless_woken(pid, wake, mark);"));
    assert!(
        REST.contains("rest_as(round >= super::reply_wait::FAST_ROUNDS, mark);"),
        "the locks rest as before"
    );
}
