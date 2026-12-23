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

//! A connection's queues and its reassembly, apart from the wire: ACCEPT
//! and the send buffer refuse past their bounds, a read of nothing takes
//! nothing, and out-of-order segments are held to their bound, the longer
//! kept at one number, and drained in sequence order across the wrap, never
//! past a gap and never back over what was already read.

use crate::peer::LOCAL;
use crate::state::{Entry, Reasm, RX_DEPTH};
use crate::tcp::{Endpoint4, Tcb, REASM_MAX_SEGS, SND_BUF_MAX};

fn entry() -> Entry {
    Entry::new(1, 1, 0, Tcb::listen(Endpoint4 { ip: LOCAL, port: 80 }))
}

#[test]
fn accept_and_the_send_buffer_refuse_past_their_bounds() {
    let mut e = entry();
    assert!((0..RX_DEPTH as u32).all(|h| e.push_accept(h)));
    assert!(!e.push_accept(99));
    assert!(e.enqueue_send(&vec![0; SND_BUF_MAX]));
    assert!(!e.enqueue_send(b"x"));
}

#[test]
fn a_read_of_nothing_takes_nothing() {
    let mut e = entry();
    e.rx.push_back(b"abc".to_vec());
    assert_eq!(e.take_rx(0), None);
    assert_eq!(e.rx.len(), 1);
}

#[test]
fn held_segments_are_bounded_and_the_longer_kept() {
    let mut r = Reasm::new();
    r.insert(5, Vec::new());
    assert!(r.is_empty(), "an empty segment is not held");
    (1..=REASM_MAX_SEGS as u32).for_each(|i| r.insert(100 * i, vec![1]));
    r.insert(0, b"late".to_vec());
    assert!(r.drain_contiguous(0).is_empty(), "past the bound");
    let mut r = Reasm::new();
    r.insert(10, b"abcd".to_vec());
    r.insert(10, b"ab".to_vec());
    assert_eq!(r.drain_contiguous(10), b"abcd");
}

#[test]
fn the_drain_follows_sequence_order_across_the_wrap() {
    let mut r = Reasm::new();
    r.insert(0, b"cd".to_vec());
    r.insert(0xFFFF_FFFE, b"ab".to_vec());
    assert_eq!(r.drain_contiguous(0xFFFF_FFFE), b"abcd");
}

#[test]
fn the_drain_stops_at_a_gap_and_never_goes_back() {
    let mut r = Reasm::new();
    r.insert(20, b"later".to_vec());
    assert!(r.drain_contiguous(10).is_empty() && !r.is_empty(), "held past the gap");
    let mut r = Reasm::new();
    r.insert(0, b"aaaaa".to_vec());
    r.insert(10, b"x".to_vec());
    assert_eq!(r.drain_contiguous(10), b"x", "the old one is dropped, not read again");
}
