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

//! Reno congestion control (RFC 5681) with net.tcp's 1460-byte segments:
//! slow start up to the threshold and additive increase from it, a timeout
//! back to one segment over a threshold of at least two, fast retransmit
//! on the third duplicate ACK and one segment more on each after it.

use crate::tcp::cc::Cc;
use crate::tcp::{INIT_CWND, MSS};

const SEG: u32 = MSS as u32;

#[test]
fn a_timeout_drops_to_one_segment_then_slow_start_meets_the_threshold() {
    let mut c = Cc::new();
    assert_eq!(c.cwnd(), INIT_CWND);
    c.on_rto();
    assert_eq!(c.cwnd(), SEG, "one segment");
    c.on_new_ack();
    assert_eq!(c.cwnd(), 2 * SEG, "slow start, up to a threshold of two");
    c.on_new_ack();
    assert_eq!(c.cwnd(), 2 * SEG + SEG / 2, "at the threshold, a segment per window");
}

#[test]
fn the_third_duplicate_ack_retransmits_and_each_after_it_inflates() {
    let mut c = Cc::new();
    assert!(!c.on_dup_ack() && !c.on_dup_ack());
    assert_eq!(c.cwnd(), INIT_CWND, "two duplicates change nothing");
    assert!(c.on_dup_ack(), "the third retransmits");
    let half = (INIT_CWND / 2).max(2 * SEG);
    assert_eq!(c.cwnd(), half + 3 * SEG, "the threshold and the three that left");
    assert!(!c.on_dup_ack());
    assert_eq!(c.cwnd(), half + 4 * SEG);
}

#[test]
fn a_new_ack_or_a_timeout_starts_the_duplicate_count_over() {
    let mut c = Cc::new();
    c.on_dup_ack();
    c.on_dup_ack();
    c.on_new_ack();
    assert!(!c.on_dup_ack() && !c.on_dup_ack() && c.on_dup_ack(), "after a new ACK");
    let mut c = Cc::new();
    c.on_dup_ack();
    c.on_dup_ack();
    c.on_rto();
    assert!(!c.on_dup_ack() && !c.on_dup_ack() && c.on_dup_ack(), "after a timeout");
}

#[test]
fn a_window_past_a_segment_squared_still_grows() {
    let mut c = Cc::new();
    (0..1500).for_each(|_| {
        c.on_dup_ack();
    });
    let big = c.cwnd();
    assert!(big > SEG * SEG);
    c.on_new_ack();
    assert_eq!(c.cwnd(), big + 1, "by at least a byte");
}
