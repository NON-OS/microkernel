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

//! A quiet link, or a controller with nothing to say, wakes the capsule
//! about 125 times a second rather than a thousand, and driver.xhci0 the
//! same less: each look is an interrupt IN and a bulk IN poll. Anything
//! heard brings the looks a millisecond apart again, so a command's answer
//! or a device's next report is taken as soon as before, and none waits
//! more than `MOST_MS` past its arrival. Counted on a simulated clock.

use crate::rest::{Rest, MOST_MS, QUIET_LOOKS};

/// What the transport did over a span: the looks (each two polls of
/// driver.xhci0, and one wakeup of the capsule when it found nothing),
/// and the longest any packet waited past its arrival.
struct Run {
    looks: u32,
    waited_most: u64,
}

/// Looks at the controller for `span_ms` while packets arrive at the
/// times in `arrive`, resting by `rest` after each empty look.
fn run(span_ms: u64, arrive: &[u64], mut rest: impl FnMut(Option<u64>) -> u64) -> Run {
    let (mut now, mut next, mut looks, mut waited_most) = (0u64, 0usize, 0u32, 0u64);
    while now < span_ms {
        looks += 1;
        match arrive.get(next) {
            Some(&at) if at <= now => {
                waited_most = waited_most.max(now - at);
                next += 1;
                rest(Some(at));
            }
            _ => now += rest(None),
        }
    }
    Run { looks, waited_most }
}

/// The transport as it was: a millisecond between two empty looks.
fn before(span_ms: u64, arrive: &[u64]) -> Run {
    run(span_ms, arrive, |_| 1)
}

fn after(span_ms: u64, arrive: &[u64]) -> Run {
    let mut r = Rest::new();
    run(span_ms, arrive, |heard| match heard {
        Some(_) => {
            r.heard();
            0
        }
        None => r.next_ms(),
    })
}

#[test]
fn a_quiet_second_is_an_eighth_of_the_looks() {
    let (was, now) = (before(1_000, &[]), after(1_000, &[]));
    assert_eq!(was.looks, 1_000, "a look a millisecond");
    assert!(now.looks <= 145, "{} looks", now.looks);
    assert!(now.looks * 7 < was.looks, "{} against {}", now.looks, was.looks);
    let (was, now) = (before(60_000, &[]), after(60_000, &[]));
    assert_eq!((was.looks, now.looks / 60 <= 126), (60_000, true), "{} a minute", now.looks);
}

#[test]
fn an_answer_within_the_quiet_looks_is_taken_as_soon_as_before() {
    for at in 0..=u64::from(QUIET_LOOKS) {
        let (was, now) = (before(100, &[at]), after(100, &[at]));
        assert_eq!(now.waited_most, was.waited_most, "an answer {at} ms after the send");
        assert_eq!(now.waited_most, 0);
    }
}

#[test]
fn no_packet_waits_more_than_the_longest_rest() {
    for at in [17, 18, 20, 25, 99, 500, 999, 4_321] {
        let now = after(5_000, &[at]);
        assert!(now.waited_most < MOST_MS, "at {at}: {} ms", now.waited_most);
    }
}

#[test]
fn reports_a_connection_interval_apart_are_never_kept_waiting() {
    // A mouse in use, a report each 7.5 ms connection interval, rounded.
    let reports: Vec<u64> = (0..400).map(|i| i * 15 / 2).collect();
    let (was, now) = (before(3_000, &reports), after(3_000, &reports));
    assert_eq!((was.waited_most, now.waited_most), (0, 0));
    // A slower device, 30 ms apart: each report waits less than a rest.
    let slow: Vec<u64> = (0..100).map(|i| i * 30).collect();
    assert!(after(3_000, &slow).waited_most < MOST_MS);
}

#[test]
fn the_rests_grow_to_the_most_and_fall_back_when_heard() {
    let mut r = Rest::new();
    let rests: Vec<u64> = (0..QUIET_LOOKS + 6).map(|_| r.next_ms()).collect();
    let quiet = QUIET_LOOKS as usize;
    assert!(rests[..quiet].iter().all(|ms| *ms == 1), "{rests:?}");
    assert_eq!(&rests[quiet..], &[2, 4, 8, 8, 8, 8]);
    r.heard();
    assert_eq!(r.next_ms(), 1);
    let mut long = Rest::new();
    assert!((0..1_000_000).all(|_| long.next_ms() <= MOST_MS));
}
