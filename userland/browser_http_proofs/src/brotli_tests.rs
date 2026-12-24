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

//! The Brotli content coding (RFC 7932): a page sent as `br` decodes to
//! its bytes, with or without chunked framing; one cut short, corrupt or
//! past its cap is refused whole, since the decoder gives no part back.
//! The cap is the inflate cap, and never more than `BR_MAX_RATIO` times
//! the coded size.

use crate::browser::http::response::parse;
use crate::browser::http::response::undo_coding::{br_cap, brotli, BR_MAX_RATIO};
use crate::vectors::PAGE;
use nonos_inflate::MAX_OUT;

/* A Brotli stream holding `plain` in one stored meta-block (RFC 7932
9.2), as an encoder writes data it cannot shrink: WBITS 16, a meta-block
of MLEN bytes marked uncompressed, then an empty last meta-block. */
fn stored(plain: &[u8]) -> Vec<u8> {
    assert!(!plain.is_empty() && plain.len() <= 1 << 16);
    let mut w = Bits::default();
    w.put(0, 1); // WBITS 16
    w.put(0, 1); // ISLAST 0
    w.put(0, 2); // MNIBBLES 4
    w.put(plain.len() as u64 - 1, 16); // MLEN - 1
    w.put(1, 1); // ISUNCOMPRESSED
    w.put(0, (8 - w.n % 8) % 8); // to a byte
    w.out.extend_from_slice(plain);
    w.put(1, 1); // ISLAST 1
    w.put(1, 1); // ISLASTEMPTY 1
    w.put(0, 6);
    w.out
}

/// Bits written least significant first, as Brotli reads them.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    acc: u64,
    n: u32,
}

impl Bits {
    fn put(&mut self, v: u64, bits: u32) {
        self.acc |= v << self.n;
        self.n += bits;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
}

fn response(fields: &str, body: &[u8]) -> Vec<u8> {
    let mut r =
        format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n{fields}\r\n")
            .into_bytes();
    r.extend_from_slice(body);
    r
}

fn chunked(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in body.chunks(7) {
        out.extend_from_slice(format!("{:x}\r\n", part.len()).as_bytes());
        out.extend_from_slice(part);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"0\r\n\r\n");
    out
}

/* The streams the reference encoder made for the decoder's own tests,
each after its 13-byte header (nonos_brotli tests/common/streams.rs). */
fn reference() -> Vec<&'static [u8]> {
    const STREAMS: &[u8] = include_bytes!("../../nonos_brotli/tests/data/streams.dat");
    let (mut all, mut at) = (Vec::new(), 0);
    while at + 13 <= STREAMS.len() {
        let len = u32::from_le_bytes([
            STREAMS[at + 9],
            STREAMS[at + 10],
            STREAMS[at + 11],
            STREAMS[at + 12],
        ]);
        all.push(&STREAMS[at + 13..at + 13 + len as usize]);
        at += 13 + len as usize;
    }
    all
}

#[test]
fn a_page_sent_as_br_reads_as_its_bytes() {
    let br = stored(PAGE);
    assert_eq!(
        nonos_brotli::decompress(&br, PAGE.len()).as_deref(),
        Ok(PAGE),
        "the stream is good"
    );
    let sized = response(&format!("Content-Encoding: br\r\nContent-Length: {}\r\n", br.len()), &br);
    assert_eq!(parse(&sized).map(|r| r.body).as_deref(), Some(PAGE));
    let framed = response("Content-Encoding: br\r\nTransfer-Encoding: chunked\r\n", &chunked(&br));
    assert_eq!(parse(&framed).map(|r| r.body).as_deref(), Some(PAGE));
    let named = response(&format!("Content-Encoding: BR\r\nContent-Length: {}\r\n", br.len()), &br);
    assert_eq!(parse(&named).map(|r| r.body).as_deref(), Some(PAGE), "the name in any case");
}

#[test]
fn a_br_body_cut_short_or_corrupt_is_refused_whole() {
    let br = stored(PAGE);
    for cut in [1, br.len() / 2, br.len() - 1] {
        let short =
            response(&format!("Content-Encoding: br\r\nContent-Length: {cut}\r\n"), &br[..cut]);
        assert!(parse(&short).is_none(), "cut at {cut} of {}", br.len());
    }
    let mut bad = br.clone();
    bad[0] = 0xff;
    let corrupt =
        response(&format!("Content-Encoding: br\r\nContent-Length: {}\r\n", bad.len()), &bad);
    assert!(parse(&corrupt).is_none(), "a stream that breaks the format");
    let gz_over_br =
        response(&format!("Content-Encoding: br, gzip\r\nContent-Length: {}\r\n", br.len()), &br);
    assert!(parse(&gz_over_br).is_none(), "the codings are undone in order");
}

#[test]
fn every_reference_stream_decodes_within_its_cap_and_not_past_it() {
    let streams = reference();
    assert!(streams.len() > 20, "{} streams", streams.len());
    for s in streams {
        let whole = nonos_brotli::decompress(s, MAX_OUT).expect("a reference stream");
        if whole.is_empty() {
            continue;
        }
        assert_eq!(brotli(s, whole.len()).map(|(b, done)| (b == whole, done)), Some((true, true)));
        assert!(brotli(s, whole.len() - 1).is_none(), "one byte past the cap");
        let fits = whole.len() <= br_cap(s.len());
        assert_eq!(brotli(s, br_cap(s.len())).is_some(), fits, "{} from {}", whole.len(), s.len());
    }
}

#[test]
fn the_cap_is_the_inflate_cap_and_the_ratio() {
    assert_eq!(BR_MAX_RATIO, 256);
    assert_eq!(br_cap(0), 0);
    assert_eq!(br_cap(100), 25_600);
    assert_eq!(br_cap(MAX_OUT / BR_MAX_RATIO), MAX_OUT);
    assert_eq!(br_cap(MAX_OUT), MAX_OUT, "never past the inflate cap");
    assert_eq!(br_cap(usize::MAX), MAX_OUT, "no overflow");
    let undo = include_str!("../../capsule_browser/src/browser/http/response/undo_coding.rs");
    assert!(undo.contains("Coding::Br => return brotli(data, br_cap(data.len())),"));
}
