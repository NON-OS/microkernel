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

//! What reassembly drains into a queue without room for all of it is held
//! again at RCV.NXT, not dropped, so a retransmission of only its first
//! bytes brings the rest in with it.

use super::handshake::local_port;
use crate::peer::{connect, drain, fresh, inject, numbers, recv, sent, Seg, ACK};
use crate::state::RX_DEPTH;
use crate::tcp::MSS;

/// Byte `i` of the stream from `start`.
fn bytes(start: u32, len: usize) -> Vec<u8> {
    (0..len).map(|i| (start as usize + i) as u8).collect()
}

#[test]
fn a_drained_block_the_queue_cannot_take_is_held_again() {
    let _g = fresh();
    let h = connect();
    let port = local_port(h);
    let (snd_nxt, mut nxt, _) = numbers(h);
    for _ in 0..RX_DEPTH - 2 {
        inject(Seg::from_peer(port, nxt, snd_nxt, ACK, &bytes(nxt, MSS)));
        nxt = nxt.wrapping_add(MSS as u32);
    }
    // Two pieces of room: nearly two segments held behind a gap of 100.
    let ahead = nxt.wrapping_add(100);
    let second = ahead.wrapping_add(MSS as u32);
    inject(Seg::from_peer(port, ahead, snd_nxt, ACK, &bytes(ahead, MSS)));
    inject(Seg::from_peer(port, second, snd_nxt, ACK, &bytes(second, MSS - 200)));
    inject(Seg::from_peer(port, nxt, snd_nxt, ACK, &bytes(nxt, 100)));
    drain();
    // The gap and one segment fit; the last MSS - 200 bytes did not.
    let held_at = nxt.wrapping_add(100 + MSS as u32);
    assert_eq!(numbers(h).1, held_at);
    for _ in 0..3 {
        assert_eq!(recv(h).0, 0);
    }
    let _ = sent();
    // Ten bytes at RCV.NXT, as a peer's smaller retransmission sends them.
    inject(Seg::from_peer(port, held_at, snd_nxt, ACK, &bytes(held_at, 10)));
    drain();
    let end = held_at.wrapping_add((MSS - 200) as u32);
    assert_eq!(numbers(h).1, end, "the held rest came in behind the ten bytes");
    assert!(sent().iter().any(|s| s.has(ACK) && s.ack == end));
}
