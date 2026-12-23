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

//! ESTABLISHED's ACK handling on the wire (RFC 9293 3.10.7.4, RFC 5681).
//! Data without the ACK bit is not taken; a new ACK opens the congestion
//! window; the send window is taken from neither an older ACK nor a segment
//! older than the last update; three duplicates of SND.UNA with nothing
//! else in them retransmit, and none moves the window while nothing is in
//! flight; an ACK past SND.NXT is answered; and a FIN is taken neither ahead
//! of RCV.NXT nor ahead of held data.

use super::handshake::local_port;
use crate::peer::{connect, drain, fresh, inject, numbers, recv, send, sent, state_of};
use crate::peer::{Seg, ACK, FIN, PSH};
use crate::protocol::E_RX_EMPTY;
use crate::state::TABLE;

const ESTABLISHED: u8 = 3;

fn peer(h: u32, seq: u32, ack: u32, flags: u8, window: u16, data: &[u8]) {
    let mut s = Seg::from_peer(local_port(h), seq, ack, flags, data);
    s.window = window;
    inject(s);
    drain();
}

fn entry<R>(h: u32, f: impl FnOnce(&crate::state::Entry) -> R) -> R {
    f(TABLE.lock().by_handle_mut(h).expect("held"))
}

#[test]
fn data_without_the_ack_bit_is_not_taken() {
    let _g = fresh();
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    peer(h, rcv, snd, PSH, 65535, b"bare");
    assert_eq!(recv(h).0, E_RX_EMPTY);
}

#[test]
fn a_new_ack_opens_the_congestion_window() {
    let _g = fresh();
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    let before = entry(h, |e| e.cc.cwnd());
    assert_eq!(send(h, b"abc"), 0);
    peer(h, rcv, snd.wrapping_add(3), ACK, 65535, &[]);
    assert!(entry(h, |e| e.cc.cwnd()) > before);
}

#[test]
fn the_window_follows_neither_an_older_ack_nor_an_older_segment() {
    let _g = fresh();
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    assert_eq!(send(h, b"abc"), 0);
    peer(h, rcv, snd.wrapping_add(3), ACK, 1000, b"x");
    peer(h, rcv.wrapping_add(1), snd, ACK, 100, b"y");
    assert_eq!(entry(h, |e| e.tcb.send.wnd), 1000, "an older ACK");
    peer(h, rcv.wrapping_add(12), snd.wrapping_add(3), ACK, 2000, &[]);
    peer(h, rcv.wrapping_add(2), snd.wrapping_add(3), ACK, 300, &[]);
    assert_eq!(entry(h, |e| e.tcb.send.wnd), 2000, "an older segment");
}

#[test]
fn only_bare_duplicates_of_snd_una_retransmit() {
    let _g = fresh();
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    let before = entry(h, |e| e.cc.cwnd());
    (0..3).for_each(|_| peer(h, rcv, snd, ACK, 65535, &[]));
    assert_eq!(entry(h, |e| e.cc.cwnd()), before, "nothing in flight");
    assert_eq!(send(h, b"abc"), 0);
    let _ = sent();
    (0..3).for_each(|_| peer(h, rcv, snd.wrapping_sub(1), ACK, 65535, &[]));
    let mut at = rcv;
    for d in [b"d", b"e", b"f"] {
        peer(h, at, snd, ACK, 65535, d);
        at = at.wrapping_add(1);
    }
    assert!(!sent().iter().any(|s| s.payload == b"abc"), "no fast retransmit");
    (0..3).for_each(|_| peer(h, at, snd, ACK, 65535, &[]));
    assert!(sent().iter().any(|s| s.payload == b"abc"), "three bare duplicates");
}

#[test]
fn an_ack_past_snd_nxt_is_answered() {
    let _g = fresh();
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    let _ = sent();
    peer(h, rcv, snd.wrapping_add(1), ACK, 65535, &[]);
    assert_eq!(sent().len(), 1);
}

#[test]
fn a_fin_is_taken_neither_ahead_of_rcv_nxt_nor_ahead_of_held_data() {
    let _g = fresh();
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    peer(h, rcv.wrapping_add(5), snd, ACK | FIN, 65535, &[]);
    assert_eq!(state_of(h), Some(ESTABLISHED), "ahead of RCV.NXT");
    peer(h, rcv.wrapping_add(10), snd, ACK, 65535, b"held");
    peer(h, rcv, snd, ACK | FIN, 65535, &[]);
    assert_eq!(state_of(h), Some(ESTABLISHED), "ahead of held data");
}
