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

//! Karn: no RTT sample comes from a segment sent more than once (RFC 6298
//! section 3), a fast retransmit included. An ACK that takes a resent
//! segment says nothing about which of its sends it answers.

use super::handshake::local_port;
use crate::peer::{connect, drain, fresh, inject, numbers, send, sent, Seg, ACK};

fn at(ms: u64) {
    nonos_libc::set_time(ms as i64);
    crate::server::tick::tick();
}

fn rto(h: u32) -> u32 {
    crate::state::TABLE.lock().by_handle_mut(h).expect("open").rtt.rto_ms()
}

#[test]
fn an_ack_of_a_fast_retransmitted_segment_takes_no_rtt_sample() {
    let _g = fresh();
    let h = connect();
    let port = local_port(h);
    let (_, rcv_nxt, una) = numbers(h);
    let start = crate::clock::now_ms();
    for chunk in [b"aaaa", b"bbbb", b"cccc"] {
        assert_eq!(send(h, chunk), 0);
    }
    let (snd_nxt, _, _) = numbers(h);
    let _ = sent();
    let before = rto(h);

    at(start + 10);
    for _ in 0..3 {
        inject(Seg::from_peer(port, rcv_nxt, una, ACK, &[]));
    }
    drain();
    let resent = sent().into_iter().filter(|s| s.seq == una && s.payload == b"aaaa").count();
    assert_eq!(resent, 1, "the third duplicate ACK resends the oldest segment");

    // Inside the first RTO, so no timer retransmit or backoff moves it.
    at(start + 500);
    inject(Seg::from_peer(port, rcv_nxt, snd_nxt, ACK, &[]));
    drain();
    assert_eq!(numbers(h).2, snd_nxt, "everything acknowledged");
    assert_eq!(rto(h), before, "no sample from the resent segment");
}
