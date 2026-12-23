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

//! The closing states on the wire (RFC 9293 3.10.7.4). Only an ACK of our
//! FIN moves FIN-WAIT-1 on and takes SND.UNA with it; a FIN ahead of RCV.NXT
//! or of held data is not taken; a FIN crossing ours goes through CLOSING to
//! TIME-WAIT, where a FIN resent is acknowledged and restarts it; an
//! out-of-window segment is answered with an ACK; and so, in CLOSE-WAIT, is
//! an ACK from further back than any window.

use super::handshake::local_port;
use crate::peer::{connect, drain, fresh, inject, numbers, request, send, sent, state_of};
use crate::peer::{handle_body, Seg, ACK, FIN};
use crate::protocol::OP_CLOSE;
use crate::state::{TimerKind, TABLE};
use crate::tcp::msl_2_ms;

const CLOSE_WAIT: u8 = 4;
const FIN_WAIT_1: u8 = 5;
const FIN_WAIT_2: u8 = 6;
const CLOSING: u8 = 7;
const TIME_WAIT: u8 = 8;

/// A connection we have closed: (handle, port, our FIN's number, RCV.NXT).
fn closed() -> (u32, u16, u32, u32) {
    let h = connect();
    let (snd, rcv, _) = numbers(h);
    assert_eq!(request(OP_CLOSE, &handle_body(h)).0, 0);
    assert_eq!(state_of(h), Some(FIN_WAIT_1));
    (h, local_port(h), snd, rcv)
}

fn peer(port: u16, seq: u32, ack: u32, flags: u8) {
    inject(Seg::from_peer(port, seq, ack, flags, &[]));
    drain();
}

#[test]
fn only_an_ack_of_our_fin_moves_fin_wait_1_on() {
    let _g = fresh();
    let (h, port, fin, rcv) = closed();
    peer(port, rcv, fin, ACK);
    assert_eq!(state_of(h), Some(FIN_WAIT_1), "short of our FIN");
    peer(port, rcv, fin.wrapping_add(1), ACK);
    assert_eq!(state_of(h), Some(FIN_WAIT_2));
    assert_eq!(numbers(h).2, fin.wrapping_add(1), "SND.UNA past our FIN");
}

#[test]
fn a_fin_ahead_of_rcv_nxt_or_of_held_data_is_not_taken() {
    let _g = fresh();
    let (h, port, fin, rcv) = closed();
    peer(port, rcv, fin.wrapping_add(1), ACK);
    peer(port, rcv.wrapping_add(5), fin.wrapping_add(1), ACK | FIN);
    assert_eq!(state_of(h), Some(FIN_WAIT_2), "ahead of RCV.NXT");
    inject(Seg::from_peer(port, rcv.wrapping_add(10), fin.wrapping_add(1), ACK, b"zz"));
    peer(port, rcv, fin.wrapping_add(1), ACK | FIN);
    assert_eq!(state_of(h), Some(FIN_WAIT_2), "ahead of data held");
}

#[test]
fn crossing_fins_go_through_closing_and_a_resent_fin_restarts_time_wait() {
    let _g = fresh();
    let (h, port, fin, rcv) = closed();
    peer(port, rcv, fin, ACK | FIN);
    assert_eq!(state_of(h), Some(CLOSING));
    peer(port, rcv.wrapping_add(1), fin.wrapping_add(1), ACK);
    assert_eq!(state_of(h), Some(TIME_WAIT));
    nonos_libc::advance(5_000);
    let _ = sent();
    peer(port, rcv, fin.wrapping_add(1), ACK | FIN);
    assert_eq!(sent().iter().filter(|s| s.flags == ACK).count(), 1, "acknowledged again");
    assert_eq!(state_of(h), Some(TIME_WAIT));
    let now = nonos_libc::mk_time_millis() as u64;
    let ends = TABLE.lock().timers.deadline_of(h, TimerKind::TimeWait);
    assert_eq!(ends, Some(now + msl_2_ms()), "2 MSL from the FIN resent");
}

#[test]
fn an_out_of_window_segment_while_closing_is_answered() {
    let _g = fresh();
    let (h, port, fin, rcv) = closed();
    peer(port, rcv, fin.wrapping_add(1), ACK);
    let _ = sent();
    peer(port, rcv.wrapping_add(1 << 30), fin.wrapping_add(1), ACK | FIN);
    assert_eq!(sent().len(), 1, "an ACK");
    assert_eq!(state_of(h), Some(FIN_WAIT_2));
}

#[test]
fn close_wait_answers_an_ack_from_further_back_than_any_window() {
    let _g = fresh();
    let h = connect();
    let port = local_port(h);
    let (snd, rcv, _) = numbers(h);
    assert_eq!(send(h, b"abc"), 0);
    peer(port, rcv, snd, ACK | FIN);
    assert_eq!(state_of(h), Some(CLOSE_WAIT));
    let _ = sent();
    peer(port, rcv.wrapping_add(1), snd.wrapping_sub(100_000), ACK);
    assert_eq!(sent().len(), 1, "an ACK back (RFC 5961 5.2)");
    assert_eq!(numbers(h).2, snd);
}
