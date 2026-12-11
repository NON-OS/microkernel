// NONOS Operating System (AGPL-3.0-or-later)
//! The answer of a proxy is believed only after its length and marker are
//! checked against the buffer it was read into.

use crate::tunnel_answer::{decode, Malformed, ANSWER_BUF, ANSWER_MAX, CLOSED, LOST, OPEN};

#[test]
fn open_and_closed_answers_carry_their_bytes() {
    let rx = [OPEN, b'h', b'i', 0xee];
    assert_eq!(decode(&rx, 3), Ok((false, &b"hi"[..])));
    let rx = [CLOSED];
    assert_eq!(decode(&rx, 1), Ok((true, &b""[..])));
}

#[test]
fn a_lost_or_unknown_marker_is_not_stream_bytes() {
    assert_eq!(decode(&[LOST], 1), Err(Malformed::Lost));
    assert_eq!(decode(&[9, 1], 2), Err(Malformed::Marker(9)));
    assert_eq!(decode(&[OPEN], 0), Err(Malformed::Empty));
}

#[test]
fn a_length_past_the_buffer_or_any_answer_is_refused() {
    assert_eq!(decode(&[OPEN, 1], 3), Err(Malformed::Oversized));
    assert_eq!(decode(&[OPEN], -1), Err(Malformed::Empty));
    let rx = vec![OPEN; ANSWER_BUF];
    assert_eq!(decode(&rx, ANSWER_MAX as i64).map(|a| a.1.len()), Ok(ANSWER_MAX - 1));
    assert_eq!(decode(&rx, ANSWER_MAX as i64 + 1), Err(Malformed::Oversized));
}
