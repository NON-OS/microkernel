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

//! The clock from HTTP Date answers: the interval of every answer holds the true
//! offset, most hosts outvote a liar, and requests aimed at the servers'
//! second boundaries bring the offset within half a second.

use crate::htp::aim::wait_ms;
use crate::htp::interval::{agreed, bounds, offset, Sample};

/// A server `true_off` ms ahead of the local clock answering a request sent
/// at local `sent` with round trip `rtt`, stamped `stamp` ms into it.
fn answer(true_off: i64, sent: i64, rtt: i64, stamp: i64) -> Sample {
    let at_server = sent + stamp + true_off;
    Sample { sent_ms: sent, recv_ms: sent + rtt, date_s: at_server.div_euclid(1000) }
}

#[test]
fn every_answer_holds_the_true_offset() {
    for true_off in [-90_000, -1, 0, 1, 499, 999, 1000, 37_123] {
        for sent in (0..3000).step_by(37) {
            for (rtt, stamp) in [(0, 0), (40, 0), (40, 40), (300, 150), (999, 3)] {
                let (lo, hi) = bounds(answer(true_off, sent, rtt, stamp)).unwrap();
                assert!(lo <= true_off && true_off <= hi, "{true_off} {sent} {rtt} {stamp}: {lo}..{hi}");
            }
        }
    }
    assert_eq!(bounds(Sample { sent_ms: 10, recv_ms: 9, date_s: 0 }), None, "back before it went");
}

#[test]
fn most_hosts_outvote_a_liar() {
    let true_off = 4_321;
    let mut iv: Vec<_> = (0..4).map(|i| bounds(answer(true_off, 100 * i, 80, 40)).unwrap()).collect();
    iv.push((true_off + 3_600_000, true_off + 3_601_000)); // an hour off
    let ((lo, hi), n) = agreed(&iv).unwrap();
    assert_eq!(n, 4);
    assert!(lo <= true_off && true_off <= hi);
    // Two liars of five who agree with each other still lose.
    iv.push((true_off + 3_600_000, true_off + 3_601_000));
    assert_eq!(agreed(&iv).unwrap().1, 4);
    // No majority, no offset: two hosts that disagree say nothing.
    assert_eq!(offset(&[(0, 900), (5_000, 5_900)], 2_000), None);
    assert_eq!(agreed(&[]), None);
    assert_eq!(agreed(&[(5, 1)]), None, "an empty interval agrees with nothing");
}

#[test]
fn aimed_requests_bring_one_host_within_half_a_second() {
    for true_off in [-7_777, 0, 250, 999, 12_345, 600_001] {
        for rtt in [20, 80, 300, 700] {
            let (mut now, mut iv) = (1_000_000i64, (i64::MIN / 4, i64::MAX / 4));
            for _ in 0..8 {
                let (lo, hi) = if iv.1 - iv.0 > 100_000 { (0, 0) } else { iv };
                now += wait_ms(now, (lo, hi), rtt);
                let s = bounds(answer(true_off, now, rtt, rtt / 2)).unwrap();
                iv = (iv.0.max(s.0), iv.1.min(s.1));
                assert!(iv.0 <= true_off && true_off <= iv.1);
                now += rtt + 50;
            }
            let got = offset(&[iv], 1_000 + rtt).unwrap();
            assert!((got - true_off).abs() < 500, "{true_off} rtt {rtt}: {iv:?} gives {got}");
        }
    }
}
