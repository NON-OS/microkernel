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

//! The directory's HTTP answer as net.nym reads it, against RFC 9112: a body
//! is taken by its Content-Length or by its chunked framing, a status other
//! than 200 is refused, and a frame that cannot be read gives nothing.

use crate::directory_sync::http::parse::body;

fn answer(headers: &str, payload: &[u8]) -> Vec<u8> {
    [headers.as_bytes(), b"\r\n\r\n", payload].concat()
}

#[test]
fn a_body_is_taken_by_its_content_length() {
    let r = answer("HTTP/1.1 200 OK\r\nContent-Length: 5", b"hello, and more");
    assert_eq!(body(&r).as_deref(), Ok(&b"hello"[..]));
    let r = answer("HTTP/1.0 200 OK\r\ncontent-LENGTH:    3", b"abc");
    assert_eq!(body(&r).as_deref(), Ok(&b"abc"[..]), "names are case-insensitive");
}

#[test]
fn a_body_shorter_than_its_length_is_refused() {
    assert!(body(&answer("HTTP/1.1 200 OK\r\nContent-Length: 10", b"short")).is_err());
}

// RFC 9112 section 7.1, the chunked transfer coding, with an extension.
#[test]
fn a_chunked_body_is_put_back_together() {
    let chunks = b"4\r\nWiki\r\n5;name=value\r\npedia\r\nE\r\n in\r\n\r\nchunks.\r\n0\r\n\r\n";
    let r = answer("HTTP/1.1 200 OK\r\nTransfer-Encoding: Chunked", chunks);
    assert_eq!(body(&r).as_deref(), Ok(&b"Wikipedia in\r\n\r\nchunks."[..]));
}

#[test]
fn a_chunked_body_that_cannot_be_read_gives_nothing() {
    let te = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked";
    for bad in [
        &b"4\r\nWi"[..],
        b"zz\r\nWiki\r\n0\r\n\r\n",
        b"4\r\nWiki\r\n",
        b"ffffffffffffffff\r\nx\r\n0\r\n\r\n",
        b"10000000000000000\r\nx\r\n",
    ] {
        assert!(body(&answer(te, bad)).is_err(), "{:?}", String::from_utf8_lossy(bad));
    }
}

// No body is refused however it is framed, as a length of zero already is.
#[test]
fn a_chunked_answer_with_no_bytes_is_refused() {
    let r = answer("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked", b"0\r\n\r\n");
    assert!(body(&r).is_err());
}

#[test]
fn a_status_other_than_200_is_refused() {
    for status in ["HTTP/1.1 404 Not Found", "HTTP/1.1 301 Moved", "HTTP/2 200", "200 OK"] {
        assert!(
            body(&answer(&format!("{status}\r\nContent-Length: 2"), b"{}")).is_err(),
            "{status}"
        );
    }
}

#[test]
fn an_answer_with_no_end_of_headers_or_an_empty_body_is_refused() {
    assert!(body(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n{}").is_err());
    assert!(body(&answer("HTTP/1.1 200 OK\r\nContent-Length: 0", b"")).is_err());
}
