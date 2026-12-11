// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors

//! Splitting keep-alive responses into bodies.

use crate::framing;

#[test]
fn frame_splits_two_concatenated_bodies() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc");
    buf.extend_from_slice(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\ndef");
    let f1 = framing::frame(&buf).unwrap().expect("first framed");
    assert_eq!(&buf[f1.body.clone()], b"abc");
    let n1 = f1.body.end;
    let f2 = framing::frame(&buf[n1..]).unwrap().expect("second framed");
    assert_eq!(&buf[n1..][f2.body.clone()], b"def");
}

#[test]
fn frame_returns_none_when_body_incomplete() {
    let partial = b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nab";
    assert!(framing::frame(partial).unwrap().is_none());
}

#[test]
fn frame_rejects_missing_content_length_for_keepalive() {
    let no_cl = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n";
    match framing::frame(no_cl) {
        Err((retryable, _)) => assert!(retryable),
        Ok(_) => panic!("expected keep-alive framing rejection"),
    }
}

/// A Content-Length whose end wraps past usize::MAX, or one past the most a
/// pull reads, is refused, never framed as a range that runs backwards
/// (NKA-2026-129).
#[test]
fn frame_refuses_a_length_that_wraps_or_passes_the_cap() {
    let head = b"HTTP/1.1 200 OK\r\nContent-Length: ";
    let body_off = head.len() + "\r\n\r\n".len();
    let wraps = usize::MAX - body_off + 1;
    for len in [wraps, wraps + 1, usize::MAX, framing::MAX_BODY + 1] {
        let reply = [head.as_slice(), len.to_string().as_bytes(), b"\r\n\r\nabc"].concat();
        let got = framing::frame(&reply);
        assert!(matches!(got, Err((false, _))), "{len}: {:?}", got.map(|f| f.map(|f| f.body)));
    }
    let edge = [head.as_slice(), framing::MAX_BODY.to_string().as_bytes(), b"\r\n\r\n"].concat();
    assert!(framing::frame(&edge).unwrap().is_none(), "the cap itself waits for its body");
}
