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

//! Recovery from more than one loss in a window (RFC 6582, NewReno): once a
//! timeout or a fast retransmit has started recovery, an ACK that takes the
//! resent segment but not everything sent before the loss is partial, and
//! the next hole is resent at once instead of waiting out another, longer
//! timeout. The ACK that covers all of it ends recovery.

use super::handshake::local_port;
use crate::peer::{connect, drain, fresh, inject, numbers, send, sent, set_auto, Auto, Seg, ACK};
use crate::server::tick::tick;
use crate::tcp::RTO_INIT_MS;

#[test]
fn a_partial_ack_after_a_timeout_resends_the_next_hole_at_once() {
    let _g = fresh();
    set_auto(Auto { mss: Some(1460), ..Auto::plain() });
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    for _ in 0..3 {
        assert_eq!(send(h, &[7u8; 1460]), 0);
    }
    assert_eq!(sent().iter().filter(|s| !s.payload.is_empty()).count(), 3, "all three left");
    nonos_libc::advance(i64::from(RTO_INIT_MS) + 1);
    tick();
    let resent: Vec<u32> = sent().iter().map(|s| s.seq.wrapping_sub(snd)).collect();
    assert_eq!(resent, vec![0], "the timeout resends the oldest");
    inject(Seg::from_peer(local_port(h), rcv, snd.wrapping_add(1460), ACK, &[]));
    drain();
    let next: Vec<u32> = sent().iter().map(|s| s.seq.wrapping_sub(snd)).collect();
    assert_eq!(next, vec![1460], "the partial ACK resends the next hole");
    inject(Seg::from_peer(local_port(h), rcv, snd.wrapping_add(3 * 1460), ACK, &[]));
    drain();
    assert!(sent().is_empty(), "all of it taken: recovery is over");
}
