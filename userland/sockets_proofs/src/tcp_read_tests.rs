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


//! A stream read tells "nothing yet" from "the peer has finished". net.tcp
//! answers an empty queue with E_RX_EMPTY in both cases, so the read asks for
//! the connection state and, once the FIN of the peer is in, reads once more
//! before it reports the end.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use nonos_libc::{serial, set_responder};

use crate::tcp_client::tcp::{read, Read};

const TCP_MAGIC: u32 = 0x4E54_4350;
const OP_RECV: u16 = 6;
const OP_STATE: u16 = 9;
const E_RX_EMPTY: u16 = 11;
const ESTABLISHED: u8 = 3;
const CLOSE_WAIT: u8 = 4;
const FIN_WAIT_2: u8 = 6;

/// One answer of the played net.tcp, by op.
enum Answer {
    Data(&'static [u8]),
    Empty,
    State(u8),
}

fn frame(op: u16, errno: u16, payload: &[u8]) -> Vec<u8> {
    let mut f = Vec::with_capacity(20 + payload.len());
    f.extend_from_slice(&TCP_MAGIC.to_le_bytes());
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&op.to_le_bytes());
    f.extend_from_slice(&errno.to_le_bytes());
    f.extend_from_slice(&[0u8; 6]);
    f.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    f.extend_from_slice(payload);
    f
}

/// Play net.tcp with these answers in order, and keep the ops it was asked.
fn play(answers: Vec<Answer>) -> Arc<Mutex<Vec<u16>>> {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    let mut queue: VecDeque<Answer> = answers.into();
    set_responder(move |_, req| {
        let op = u16::from_le_bytes([req[6], req[7]]);
        log.lock().unwrap().push(op);
        match queue.pop_front().expect("an answer for every call") {
            Answer::Data(d) => frame(op, 0, d),
            Answer::Empty => frame(op, E_RX_EMPTY, &[]),
            Answer::State(s) => frame(op, 0, &[s]),
        }
    });
    asked
}

fn run(answers: Vec<Answer>) -> (Result<Read, u16>, Vec<u8>, Vec<u16>) {
    let asked = play(answers);
    let mut out = [0u8; 64];
    let r = read(1, 7, &mut out);
    let n = match r {
        Ok(Read::Bytes(n)) => n,
        _ => 0,
    };
    let ops = asked.lock().unwrap().clone();
    (r, out[..n].to_vec(), ops)
}

#[test]
fn bytes_are_returned_without_asking_for_the_state() {
    let _g = serial();
    let (r, got, ops) = run(vec![Answer::Data(b"HTTP/1.1 200 OK")]);
    assert!(matches!(r, Ok(Read::Bytes(15))));
    assert_eq!(got, b"HTTP/1.1 200 OK");
    assert_eq!(ops, [OP_RECV]);
}

#[test]
fn an_empty_queue_on_an_open_connection_is_nothing_yet() {
    let _g = serial();
    for open in [ESTABLISHED, FIN_WAIT_2] {
        let (r, _, ops) = run(vec![Answer::Empty, Answer::State(open)]);
        assert!(matches!(r, Ok(Read::Nothing)), "state {open}");
        assert_eq!(ops, [OP_RECV, OP_STATE]);
    }
}

#[test]
fn an_empty_queue_after_the_peers_fin_is_the_end() {
    let _g = serial();
    let (r, _, ops) = run(vec![Answer::Empty, Answer::State(CLOSE_WAIT), Answer::Empty]);
    assert!(matches!(r, Ok(Read::End)));
    assert_eq!(ops, [OP_RECV, OP_STATE, OP_RECV], "the queue is read again before the end");
}

#[test]
fn bytes_queued_with_the_fin_are_read_before_the_end() {
    let _g = serial();
    let (r, got, _) = run(vec![Answer::Empty, Answer::State(CLOSE_WAIT), Answer::Data(b"tail")]);
    assert!(matches!(r, Ok(Read::Bytes(4))));
    assert_eq!(got, b"tail");
}

#[test]
fn a_failed_state_call_is_an_error_not_the_end() {
    let _g = serial();
    let mut calls = 0;
    set_responder(move |_, req| {
        let op = u16::from_le_bytes([req[6], req[7]]);
        calls += 1;
        // An empty queue, then a state call refused: the socket is gone.
        frame(op, if calls == 1 { E_RX_EMPTY } else { 5 }, &[])
    });
    let mut out = [0u8; 8];
    assert!(read(1, 7, &mut out).is_err());
}
