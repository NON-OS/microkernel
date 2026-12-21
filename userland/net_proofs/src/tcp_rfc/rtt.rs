// NONOS Operating System (AGPL-3.0-or-later)

//! The RTT estimator of net.tcp against RFC 6298: the initial RTO, the
//! first and later samples, the variance taken from the old SRTT, the
//! doubling on backoff and the ceiling. The floor is 200 ms where RFC 6298
//! 2.4 asks for 1 s, a choice `rtt.rs` states; the tests hold that value.

use crate::tcp::rtt::Rtt;
use crate::tcp::{RTO_INIT_MS, RTO_MAX_MS, RTO_MIN_MS};

#[test]
fn the_copied_constants_are_the_capsule_ones() {
    let src = include_str!("../../../capsule_net_tcp/src/tcp/constants.rs");
    for (name, value) in
        [("RTO_MIN_MS", RTO_MIN_MS), ("RTO_MAX_MS", RTO_MAX_MS), ("RTO_INIT_MS", RTO_INIT_MS)]
    {
        let line = src.lines().find(|l| l.starts_with(&format!("pub const {name}: u32 = ")));
        let shipped = line.and_then(|l| l.rsplit(' ').next()).map(|v| v.trim_end_matches(';'));
        assert_eq!(shipped.map(|v| v.replace('_', "")), Some(value.to_string()), "{name}");
    }
}

#[test]
fn the_first_rto_is_one_second() {
    assert_eq!(Rtt::new().rto_ms(), 1_000, "RFC 6298 2.1");
}

#[test]
fn the_first_sample_sets_srtt_and_half_of_it_as_variance() {
    let mut r = Rtt::new();
    r.on_sample(100);
    assert_eq!(r.rto_ms(), 100 + 4 * 50, "RFC 6298 2.2");
}

#[test]
fn a_later_sample_moves_the_variance_from_the_old_srtt() {
    let mut r = Rtt::new();
    r.on_sample(100);
    r.on_sample(300);
    // RTTVAR = 3/4 * 50 + 1/4 * |100 - 300| = 87, SRTT = 7/8 * 100 + 1/8 * 300 = 125.
    assert_eq!(r.rto_ms(), 125 + 4 * 87, "RFC 6298 2.3");
}

#[test]
fn the_rto_stays_between_floor_and_ceiling() {
    let mut r = Rtt::new();
    for _ in 0..64 {
        r.on_sample(0);
    }
    assert_eq!(r.rto_ms(), RTO_MIN_MS);
    r.on_sample(RTO_MAX_MS);
    assert_eq!(r.rto_ms(), RTO_MAX_MS, "RFC 6298 2.5 allows a ceiling of 60 s or more");
}

#[test]
fn backoff_doubles_up_to_the_ceiling() {
    let mut r = Rtt::new();
    let mut want = 1_000;
    for _ in 0..10 {
        r.backoff();
        want = (want * 2).min(RTO_MAX_MS);
        assert_eq!(r.rto_ms(), want, "RFC 6298 5.5");
    }
}

#[test]
fn any_sample_the_sender_can_take_keeps_the_rto_in_bounds() {
    let mut s = 0x6298_0001u32;
    let mut r = Rtt::new();
    for _ in 0..200_000 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        if s.is_multiple_of(7) {
            r.backoff();
        } else {
            r.on_sample(s % (RTO_MAX_MS + 1));
        }
        assert!((RTO_MIN_MS..=RTO_MAX_MS).contains(&r.rto_ms()));
    }
}
