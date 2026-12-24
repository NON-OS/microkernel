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

//! Every response the browser refuses is refused for its own reason, and
//! the error page says which in words that hold none of the response:
//! the status line, the header cap, Content-Length against the body that
//! came, duplicate and conflicting lengths, chunked framing and codings.

use crate::browser::http::response::refusal::Refusal;
use crate::browser::http::response::{cut_short, is_complete, read};
use crate::vectors::read as vector;

const CAP: usize = 256 * 1024;

fn why(raw: &[u8]) -> Refusal {
    match read(raw) {
        Ok(r) => panic!("read as {} with {} bytes", r.status, r.body.len()),
        Err(why) => why,
    }
}

fn png(fields: &str, body: &[u8]) -> Vec<u8> {
    let mut raw =
        format!("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\n{fields}\r\n").into_bytes();
    raw.extend_from_slice(body);
    raw
}

#[test]
fn each_refused_conformance_case_names_its_reason() {
    for (name, want) in [
        ("status_4digit", Refusal::NotHttp),
        ("status_099", Refusal::NotHttp),
        ("cl_conflict", Refusal::BadLength),
        ("cl_plus_sign", Refusal::BadLength),
        ("cl_overflow", Refusal::BadLength),
        ("chunk_huge_size", Refusal::BadChunks),
        ("chunk_size_overflow", Refusal::BadChunks),
        ("ce_zstd", Refusal::UnknownCoding),
    ] {
        assert_eq!(read(&vector(&format!("cases/{name}.raw"))).err(), Some(want), "{name}");
    }
}

#[test]
fn a_stray_empty_line_is_waited_for_not_refused() {
    assert_eq!(why(b"\r"), Refusal::HeadCut { got: 1 });
    assert!(!is_complete(b"\r"), "its LF may still come");
    let r = read(b"\r\nHTTP/1.1 204 No Content\r\n\r\n").expect("reads after the empty line");
    assert_eq!(r.status, 204);
    assert_eq!(why(b"\rX"), Refusal::NotHttp);
}

#[test]
fn bytes_that_are_not_a_status_line_are_not_http() {
    for raw in [
        &b"<html>hello</html>\r\n\r\n"[..],
        b"HTTP/2 200\r\n\r\n",
        b"HTTP/1.1 20\r\n\r\n",
        b"HTTP/1.1 600 Odd\r\n\r\n",
        b"HTTP/1.1  200x\r\n\r\n",
        b"HTTP/1.1\t\r\n\r\n",
        b"ICY 200 OK\r\n\r\n",
    ] {
        assert_eq!(why(raw), Refusal::NotHttp, "{:?}", String::from_utf8_lossy(raw));
        assert!(is_complete(raw), "no more bytes can repair a status line");
    }
    assert_eq!(why(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n"), Refusal::HeadCut { got: 36 });
    assert_eq!(why(b"HTT"), Refusal::HeadCut { got: 3 });
}

/// A head of exactly `to` bytes before its blank line, Content-Length 2.
fn head_of(to: usize) -> Vec<u8> {
    let start = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nX-Pad: ";
    let mut raw = start.as_bytes().to_vec();
    raw.resize(to - 2, b'a');
    raw.extend_from_slice(b"\r\n\r\nhi");
    raw
}

#[test]
fn the_header_cap_holds_at_its_byte() {
    let r = read(&head_of(CAP)).expect("a head of the cap reads");
    assert_eq!(r.body, b"hi");
    assert_eq!(why(&head_of(CAP + 1)), Refusal::HeadTooLarge);
    /* One line with no end yet: still arriving at the cap, refused past it. */
    let mut line = b"HTTP/1.1 200 OK\r\nX: ".to_vec();
    line.resize(CAP, b'a');
    assert_eq!(why(&line), Refusal::HeadCut { got: CAP });
    line.push(b'a');
    assert_eq!(why(&line), Refusal::HeadTooLarge);
    assert!(is_complete(&line), "no more bytes can bring it under the cap");
}

#[test]
fn content_length_is_held_to_the_body_that_came() {
    assert_eq!(read(&png("Content-Length: 4\r\n", b"abcd")).unwrap().body, b"abcd");
    assert_eq!(read(&png("Content-Length: 4\r\n", b"abcdefgh")).unwrap().body, b"abcd");
    let short = png("Content-Length: 10\r\n", b"abcd");
    assert_eq!(why(&short), Refusal::Short { got: 4, declared: Some(10) });
    assert_eq!(cut_short(&short), Refusal::Short { got: 4, declared: Some(10) });
    assert_eq!(
        why(&png("Content-Length: 1\r\n", b"")),
        Refusal::Short { got: 0, declared: Some(1) }
    );
    /* A connection that closed inside the head was cut there. */
    assert_eq!(cut_short(b"HTTP/1.1 200 OK\r\n"), Refusal::HeadCut { got: 17 });
    assert_eq!(cut_short(b"<html>\r\n\r\n"), Refusal::NotHttp);
}

#[test]
fn duplicate_lengths_must_agree() {
    let same = ["Content-Length: 4\r\nContent-Length: 4\r\n", "Content-Length: 4, 4\r\n"];
    for f in same {
        assert_eq!(read(&png(f, b"abcd")).unwrap().body, b"abcd", "{f:?}");
    }
    for f in [
        "Content-Length: 4\r\nContent-Length: 5\r\n",
        "Content-Length: 4, 5\r\n",
        "Content-Length: 4\r\ncontent-length: 04x\r\n",
        "Content-Length:\r\n",
        "Content-Length: ,\r\n",
        "Content-Length: -4\r\n",
        "Content-Length: 4 4\r\n",
        "Content-Length: 0x4\r\n",
        "Content-Length: 18446744073709551616\r\n",
    ] {
        assert_eq!(why(&png(f, b"abcd")), Refusal::BadLength, "{f:?}");
    }
    /* Transfer-Encoding frames the body; the length beside it is unused. */
    let te = png("Content-Length: 99\r\nTransfer-Encoding: chunked\r\n", b"4\r\nabcd\r\n0\r\n\r\n");
    assert_eq!(read(&te).unwrap().body, b"abcd");
}

#[test]
fn malformed_chunks_are_refused_and_short_ones_said_short() {
    let te = "Transfer-Encoding: chunked\r\n";
    for body in [
        &b"zz\r\nab\r\n0\r\n\r\n"[..],
        b"-1\r\n",
        b" 4\r\nabcd\r\n0\r\n\r\n",
        b"4\r\nabcdX\r\n0\r\n\r\n",
        b"4\r\nabcd\rX0\r\n\r\n",
        b"\r\n",
        b"8000000000000000\r\n",
    ] {
        assert_eq!(why(&png(te, body)), Refusal::BadChunks, "{:?}", String::from_utf8_lossy(body));
    }
    assert_eq!(why(&png(te, b"4\r\nab")), Refusal::Short { got: 5, declared: None });
    assert_eq!(why(&png(te, b"4\r\nabcd\r\n0\r\n")), Refusal::Short { got: 12, declared: None });
    /* A page renders what came of it; an image waits for all of it. */
    let page =
        b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nab";
    assert_eq!(read(page).unwrap().body, b"ab");
}

#[test]
fn codings_it_cannot_undo_or_that_do_not_undo_are_refused() {
    for f in [
        "Content-Encoding: zstd\r\nContent-Length: 4\r\n",
        "Content-Encoding: gzip, gzip, gzip, gzip, gzip\r\nContent-Length: 4\r\n",
        "Transfer-Encoding: compress\r\n",
    ] {
        assert_eq!(why(&png(f, b"abcd")), Refusal::UnknownCoding, "{f:?}");
    }
    for (f, body) in [
        ("Content-Encoding: gzip\r\nContent-Length: 4\r\n", &b"abcd"[..]),
        ("Content-Encoding: deflate\r\nContent-Length: 4\r\n", b"\xff\xff\xff\xff"),
        ("Transfer-Encoding: chunked, chunked\r\n", b"4\r\nabcd\r\n0\r\n\r\n"),
        ("Transfer-Encoding: gzip, chunked\r\n", b"4\r\nabcd\r\n0\r\n\r\n"),
    ] {
        assert_eq!(why(&png(f, body)), Refusal::BadCoding, "{f:?}");
    }
    /* All its declared bytes came, and the gzip in them ends too soon: a
    page renders what it holds, an image is a damaged coding, not short. */
    let page = vector("cases/ce_gzip_missing_trailer.raw");
    assert!(read(&page).is_ok());
    let at = page.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let mut image = page[..at].to_vec();
    image.extend_from_slice(b"\r\nContent-Type: image/png");
    image.extend_from_slice(&page[at..]);
    assert_eq!(why(&image), Refusal::BadCoding);
    /* Without a Content-Type the same gzip of bytes that are not text. */
    assert_eq!(why(&vector("gzip_binary_no_trailer.raw")), Refusal::BadCoding);
}

#[test]
fn the_words_say_what_happened_and_hold_nothing_of_the_response() {
    let all = [
        Refusal::HeadCut { got: 7 },
        Refusal::NotHttp,
        Refusal::HeadTooLarge,
        Refusal::BadLength,
        Refusal::BadChunks,
        Refusal::UnknownCoding,
        Refusal::BadCoding,
        Refusal::Short { got: 4, declared: Some(10) },
        Refusal::Short { got: 4, declared: None },
    ];
    let words: Vec<String> = all.iter().map(|r| r.words()).collect();
    for (r, w) in all.iter().zip(&words) {
        assert!(w.is_ascii() && w.ends_with('.') && !w.contains('!'), "{r:?}: {w}");
        assert!(w.contains("nothing from it is shown") || w.contains("cut short"), "{r:?}: {w}");
        assert_eq!(words.iter().filter(|o| *o == w).count(), 1, "{r:?} shares its words");
    }
    let says = [
        "before its headers ended",
        "HTTP response",
        "256 KB of headers",
        "two lengths that disagree",
        "sizes or ends are malformed",
        "cannot unpack",
        "did not unpack cleanly",
        "4 of the 10 bytes",
        "after 4 bytes, before its end",
    ];
    for ((r, w), s) in all.iter().zip(&words).zip(says) {
        assert!(w.contains(s), "{r:?} does not say {s:?}: {w}");
    }
    /* A refused response's own bytes never reach the page. */
    let planted = png("Content-Length: 4, 5\r\nLocation: http://planted.example/\r\n", b"PLANTED");
    let w = why(&planted).words();
    assert!(!w.contains("planted") && !w.contains("PLANTED"), "{w}");
}
