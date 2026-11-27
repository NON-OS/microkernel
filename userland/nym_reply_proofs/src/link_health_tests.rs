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


//! A gateway that registers net.nym and then refuses what it seals (a key
//! mismatch): every link dies at its first sealed send, before anything
//! comes back. The integration boot showed net.nym redialling that gateway
//! forever, about every 400 ms, and the machine all but stopped.

use crate::server::link_health::{
    LinkHealth, Lost, State, COOLDOWN_MS, MAX_BACKOFF, MAX_REFUSALS, MAX_REFUSALS_UNPROVEN, MAX_UNPROVEN,
    PROVEN_MS,
};

/// The serve loop's idle tick.
const TICK_MS: i64 = 400;
/// A dial, registration included, and the first send failing.
const LINK_MS: i64 = 1_500;

/// Dials made in `span` ms against a gateway that refuses every link.
fn dials_against_a_refusing_gateway(span: i64) -> (u32, LinkHealth) {
    let mut h = LinkHealth::new();
    let (mut now, mut dials) = (0i64, 0u32);
    while now < span {
        if h.may_dial(now) {
            dials += 1;
            h.linked(now);
            now += LINK_MS;
            h.lost(now);
        }
        now += TICK_MS;
    }
    (dials, h)
}

/// The rule before this change: a lost link reset the backoff, so a link
/// that registered was redialled on the next tick whatever happened to it.
fn dials_under_the_old_rule(span: i64) -> u32 {
    let (mut now, mut dials) = (0i64, 0u32);
    while now < span {
        dials += 1;
        now += LINK_MS + TICK_MS;
    }
    dials
}

#[test]
fn a_gateway_that_refuses_what_we_seal_is_given_up_on() {
    let ten_minutes = 600_000;
    let (dials, h) = dials_against_a_refusing_gateway(ten_minutes);
    // MAX_UNPROVEN failures, a cooldown, one more try, a cooldown again.
    assert!(dials <= MAX_UNPROVEN + 2, "{dials} dials in ten minutes");
    assert!(matches!(h.state(), State::Unavailable { .. }), "{:?}", h.state());
    // What the old rule did with the same ten minutes.
    let old = dials_under_the_old_rule(ten_minutes);
    assert!(old > 300, "{old}");
    assert!(dials * 50 < old, "{dials} against {old}");
}

#[test]
fn the_wait_grows_between_failures_and_never_past_its_ceiling() {
    let mut h = LinkHealth::new();
    let (mut now, mut waits) = (0i64, Vec::new());
    assert!(h.may_dial(now));
    for _ in 1..MAX_UNPROVEN {
        h.linked(now);
        assert!(matches!(h.lost(now + 1), Lost::Unproven { .. }));
        now += TICK_MS;
        let mut skipped = 0;
        while !h.may_dial(now) {
            skipped += 1;
            now += TICK_MS;
        }
        waits.push(skipped);
    }
    assert_eq!(waits, [1, 2, 4, 8].map(|w: usize| w.min(MAX_BACKOFF)));
}

#[test]
fn unavailable_dials_nothing_until_the_cooldown_ends_then_tries_once() {
    let mut h = LinkHealth::new();
    let (mut now, mut gone) = (0i64, None);
    while gone.is_none() {
        if h.may_dial(now) {
            h.linked(now);
            if let Lost::Unavailable { until } = h.lost(now + 1) {
                gone = Some((now + 1, until));
            }
        }
        now += TICK_MS;
    }
    let (at, until) = gone.unwrap();
    assert_eq!(until - at, COOLDOWN_MS);
    while now < until {
        assert!(!h.may_dial(now), "dialled at {now}, unavailable until {until}");
        now += TICK_MS;
    }
    assert!(h.may_dial(now), "one more try once the cooldown ends");
    h.linked(now);
    assert!(matches!(h.lost(now + 1), Lost::Unavailable { .. }), "and one failure is enough again");
}

#[test]
fn a_link_that_carried_a_reply_back_is_a_loss_not_a_refusal() {
    let mut h = LinkHealth::new();
    for i in 0..100 {
        let now = i * 10_000;
        assert!(h.may_dial(now), "dial {i}");
        h.linked(now);
        h.proven();
        assert_eq!(h.lost(now + 5), Lost::Worked);
    }
}

#[test]
fn a_link_that_stayed_up_long_enough_counts_as_having_worked() {
    let mut h = LinkHealth::new();
    for i in 0..(MAX_UNPROVEN as i64 * 3) {
        let now = i * (PROVEN_MS + 1_000);
        assert!(h.may_dial(now));
        h.linked(now);
        assert_eq!(h.lost(now + PROVEN_MS), Lost::Worked);
    }
    // One second short of it is a failure.
    h.linked(0);
    assert!(matches!(h.lost(PROVEN_MS - 1), Lost::Unproven { failures: 1 }));
}

#[test]
fn refused_dials_count_toward_unavailable_too() {
    let mut h = LinkHealth::new();
    let mut now = 0;
    let mut refused = 0;
    loop {
        if h.may_dial(now) {
            refused += 1;
            if h.refused(now).is_some() {
                break;
            }
        }
        now += TICK_MS;
        assert!(now < 3_600_000, "never unavailable");
    }
    assert_eq!(refused, MAX_UNPROVEN);
    assert!(!h.may_dial(now + TICK_MS));
}

#[test]
fn a_second_report_of_one_loss_is_not_a_second_failure() {
    let mut h = LinkHealth::new();
    h.linked(0);
    assert_eq!(h.lost(1), Lost::Unproven { failures: 1 });
    assert_eq!(h.lost(2), Lost::Unproven { failures: 1 });
}

/// Dials against a gateway that keeps the link open and answers every frame
/// we send with a clear-text error, one send per tick.
fn dials_against_a_gateway_that_errs_and_never_closes(span: i64) -> (u32, LinkHealth) {
    let mut h = LinkHealth::new();
    let (mut now, mut dials, mut linked) = (0i64, 0u32, false);
    while now < span {
        if linked {
            if h.refused_send() {
                h.lost(now);
                linked = false;
            }
        } else if h.may_dial(now) {
            dials += 1;
            h.linked(now);
            linked = true;
        }
        now += TICK_MS;
    }
    (dials, h)
}

#[test]
fn a_gateway_that_answers_every_send_with_an_error_is_given_up_on() {
    // The link never closes, so before this nothing was ever lost: the
    // capsule sent, and logged the error, every tick for as long as it ran.
    let ten_minutes = 600_000;
    let (dials, h) = dials_against_a_gateway_that_errs_and_never_closes(ten_minutes);
    assert!(dials <= MAX_UNPROVEN + 2, "{dials} dials in ten minutes");
    assert!(matches!(h.state(), State::Unavailable { .. }), "{:?}", h.state());
}

#[test]
fn errors_drop_an_unproven_link_sooner_than_one_that_has_worked() {
    let mut h = LinkHealth::new();
    h.linked(0);
    for _ in 1..MAX_REFUSALS_UNPROVEN {
        assert!(!h.refused_send());
    }
    assert!(h.refused_send(), "an unproven link goes at the limit");

    let mut h = LinkHealth::new();
    h.linked(0);
    h.proven();
    for _ in 1..MAX_REFUSALS {
        assert!(!h.refused_send());
    }
    assert!(h.refused_send(), "a proven link goes at its own limit");
}

#[test]
fn a_reply_between_errors_starts_their_count_again() {
    let mut h = LinkHealth::new();
    h.linked(0);
    h.proven();
    for _ in 0..10 {
        for _ in 1..MAX_REFUSALS {
            assert!(!h.refused_send());
        }
        h.proven();
    }
}

#[test]
fn a_link_dropped_for_refusing_us_never_counts_as_having_worked() {
    let mut h = LinkHealth::new();
    h.linked(0);
    h.proven();
    while !h.refused_send() {}
    // However long it was up, and though it once carried a reply back.
    assert!(matches!(h.lost(PROVEN_MS * 10), Lost::Unproven { failures: 1 }));
}

#[test]
fn an_error_with_no_link_bound_drops_nothing() {
    let mut h = LinkHealth::new();
    assert!(!h.refused_send());
    assert_eq!(h.state(), State::Dialling);
}

mod gateway_frames {
    use crate::control::control::{note_control, Said};

    #[test]
    fn an_error_from_the_gateway_is_a_refusal() {
        let frames: [&[u8]; 3] = [
            br#"{"type":"error","message":"failed to decrypt the received message"}"#,
            br#"{"type":"typedError","error":{"type":"unexpectedKey"}}"#,
            br#"{"message":"x","type":"error"}"#,
        ];
        for f in frames {
            assert_eq!(note_control(f), Said::Refused, "{}", core::str::from_utf8(f).unwrap());
        }
    }

    #[test]
    fn running_out_of_allowance_is_its_own_answer() {
        let f = br#"{"type":"typedError","error":{"type":"out_of_bandwidth"}}"#;
        assert_eq!(note_control(f), Said::OutOfAllowance);
    }

    #[test]
    fn an_answer_or_a_notice_is_neither() {
        let frames: [&[u8]; 4] = [
            br#"{"type":"bandwidth","available_total":1000000}"#,
            br#"{"type":"send","remaining_bandwidth":1}"#,
            br#"{"type":"errorish","message":"not an error"}"#,
            b"not json at all",
        ];
        for f in frames {
            assert_eq!(note_control(f), Said::Other, "{}", core::str::from_utf8(f).unwrap());
        }
    }
}
