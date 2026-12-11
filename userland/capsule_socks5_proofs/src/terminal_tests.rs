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

//! Proofs that the terminal speaks the framing of this proxy: what it sends is
//! read as numbered stream bytes, what comes back is read past its marker
//! with a close noticed, and a missed answer is asked for again under the
//! same number and given back without the bytes being carried twice.
//!
//! The client of the terminal is nonos_route_link, so these are its frames,
//! held against the parsing of this proxy. The network it leaves by is in
//! `terminal_route_tests`.

use crate::kept_harness::{serve, Exit};
use crate::reply::Reply;
use crate::request::{ask, Ask};
use crate::route_answer::{decode, Answer, Malformed};
use crate::route_frame::{next_seq, numbered, reset, FIRST_SEQ};

fn frame(seq: u32, bytes: &[u8]) -> Vec<u8> {
    numbered(seq, bytes).unwrap_or_default()
}

/// SOCKS bytes sent bare are not a request. The proxy reads the first byte
/// of every request as a marker, and the version byte of the greeting, 5, is no
/// marker it knows: it drops the conversation and answers with an empty
/// open marker, so a client that sends it bare never gets past its greeting.
#[test]
fn a_bare_greeting_is_not_a_request_the_proxy_reads() {
    assert!(ask(&[5, 1, 0]).is_none());
}

#[test]
fn the_terminal_s_frames_are_read_as_numbered_stream_bytes() {
    match ask(&frame(FIRST_SEQ, &[5, 1, 0])) {
        Some(Ask::Numbered(1, body)) => assert_eq!(body, [5, 1, 0]),
        _ => panic!("a greeting under exchange 1"),
    }
    match ask(&frame(FIRST_SEQ, &[])) {
        Some(Ask::Numbered(1, body)) => assert!(body.is_empty(), "a poll carries nothing"),
        _ => panic!("a poll under the same number"),
    }
    assert!(matches!(ask(&reset()), Some(Ask::Reset)));
}

#[test]
fn the_terminal_reads_past_the_marker_and_notices_a_close() {
    let open = Reply::open(b"\x05\x00".to_vec()).encode();
    assert_eq!(decode(&open), Ok(Answer { closed: false, bytes: &[5, 0] }));
    let closed = Reply::closed(b"last".to_vec()).encode();
    assert_eq!(decode(&closed), Ok(Answer { closed: true, bytes: b"last" }));
    assert_eq!(decode(&[]), Err(Malformed::Empty), "an empty answer is not one the proxy sends");
}

/// A call that timed out leaves the number where it was, so the same bytes
/// go again as the same frame: the proxy carries them once and answers the
/// repeat with what it kept.
#[test]
fn a_write_whose_answer_was_lost_is_carried_once() {
    let mut exit = Exit::with(&[b"server hello"]);
    let first = serve(901, &frame(FIRST_SEQ, b"client hello"), &mut exit);
    // The answer never reached the terminal: it asks again, unchanged.
    let again = serve(901, &frame(FIRST_SEQ, b"client hello"), &mut exit);
    assert_eq!(first, again, "the same answer, given again");
    assert_eq!(exit.carried, vec![b"client hello".to_vec()], "the bytes went once");
    assert_eq!(decode(&again).map(|a| a.bytes.to_vec()), Ok(b"server hello".to_vec()));
    // The next exchange is a new number and gets new bytes.
    match ask(&frame(next_seq(FIRST_SEQ), &[])) {
        Some(Ask::Numbered(2, _)) => {}
        _ => panic!("the number moves on once an answer is taken"),
    }
}

#[test]
fn a_poll_whose_answer_was_lost_collects_it_next_time() {
    let mut exit = Exit::with(&[b"late bytes", b"after"]);
    let _lost = serve(902, &frame(FIRST_SEQ, &[]), &mut exit);
    let kept = serve(902, &frame(FIRST_SEQ, &[]), &mut exit);
    let late = decode(&kept).map(|a| a.bytes.to_vec());
    assert_eq!(late, Ok(b"late bytes".to_vec()), "nothing was lost between the polls");
    let next = serve(902, &frame(next_seq(FIRST_SEQ), &[]), &mut exit);
    assert_eq!(decode(&next).map(|a| a.bytes.to_vec()), Ok(b"after".to_vec()));
}
