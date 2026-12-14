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
//! The quote frames of ADR 0003, both ways: DEV_QUOTE carries the app, the
//! caps, the receipt and its trailer; DEV_QUOTED only the pid.

use nonos_devkey::client::EINVAL;
use nonos_devkey::quote_client::{quote_hash, quote_request, quoted, quoted_request};
use nonos_devkey::quote_wire::{parse_quote, parse_quoted, Quote, RECEIPT_MAX, TRAILER_MAX};
use nonos_devkey::wire::{
    HDR_LEN, OPS, OP_DEV_KEY, OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE, OP_DEV_PUBLISH_WITHDRAW,
    OP_DEV_QUOTE, OP_DEV_QUOTED,
};

fn reply(seq: u32, status: i32, body: &[u8]) -> Vec<u8> {
    let mut r = seq.to_le_bytes().to_vec();
    r.extend_from_slice(&status.to_le_bytes());
    r.extend_from_slice(body);
    r
}

fn ask<'a>(receipt: &'a [u8], trailer: &'a [u8]) -> Quote<'a> {
    Quote { app: b"hello", caps: 0x41, receipt, trailer }
}

#[test]
fn the_ops_are_the_table_in_order() {
    let all = [OP_DEV_KEY, OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE, OP_DEV_PUBLISH_WITHDRAW];
    assert_eq!(OPS[..4], all);
    assert_eq!(OPS[4..], [OP_DEV_QUOTE, OP_DEV_QUOTED]);
    assert_eq!((OP_DEV_QUOTE, OP_DEV_QUOTED), (64, 65));
}

#[test]
fn a_quote_request_reads_back_field_for_field() {
    let f = quote_request(3, 77, &ask(b"receipt", b"trailer")).unwrap();
    assert_eq!(u16::from_le_bytes([f[4], f[5]]), OP_DEV_QUOTE);
    let (pid, q) = parse_quote(&f[HDR_LEN..]).unwrap();
    assert_eq!((pid, q.app, q.caps), (77, &b"hello"[..], 0x41));
    assert_eq!((q.receipt, q.trailer), (&b"receipt"[..], &b"trailer"[..]));
}

#[test]
fn a_quote_request_is_refused_short_long_or_oversized() {
    let f = quote_request(3, 77, &ask(b"r", b"t")).unwrap();
    let p = &f[HDR_LEN..];
    for cut in 0..p.len() {
        assert!(parse_quote(&p[..cut]).is_none(), "cut at {cut}");
    }
    let mut long = p.to_vec();
    long.push(0);
    assert!(parse_quote(&long).is_none(), "a byte past the trailer");
    let big = vec![0; RECEIPT_MAX + 1];
    let f = quote_request(3, 77, &ask(&big, b"t")).unwrap();
    assert!(parse_quote(&f[HDR_LEN..]).is_none(), "a receipt past its most");
    let big = vec![0; TRAILER_MAX + 1];
    let f = quote_request(3, 77, &ask(b"r", &big)).unwrap();
    assert!(parse_quote(&f[HDR_LEN..]).is_none(), "a trailer past its most");
    let most = vec![0; RECEIPT_MAX];
    let f = quote_request(3, 77, &ask(&most, &[0; TRAILER_MAX])).unwrap();
    assert!(parse_quote(&f[HDR_LEN..]).is_some());
    let f = quote_request(3, 77, &Quote { app: b"a\"b", ..ask(b"r", b"t") }).unwrap();
    assert!(parse_quote(&f[HDR_LEN..]).is_none(), "an app name with a quote");
}

#[test]
fn a_quoted_request_carries_the_pid_alone() {
    let f = quoted_request(4, 77);
    assert_eq!(u16::from_le_bytes([f[4], f[5]]), OP_DEV_QUOTED);
    assert_eq!(parse_quoted(&f[HDR_LEN..]), Some(77));
    let mut long = f[HDR_LEN..].to_vec();
    long.push(0);
    assert_eq!(parse_quoted(&long), None);
}

#[test]
fn the_replies_read_back_or_are_refused_whole() {
    assert_eq!(quote_hash(&reply(3, 0, &[7; 32]), 3), Ok([7; 32]));
    assert_eq!(quote_hash(&reply(3, 0, &[7; 31]), 3), Err(EINVAL));
    assert_eq!(quote_hash(&reply(2, 0, &[7; 32]), 3), Err(EINVAL), "another request");
    assert_eq!(quote_hash(&reply(3, -19, &[]), 3), Err(-19));
    let mut b = 3u32.to_le_bytes().to_vec();
    b.extend_from_slice(b"abc");
    assert_eq!(quoted(&reply(4, 0, &b), 4), Ok(b"abc".to_vec()));
    b.push(0);
    assert_eq!(quoted(&reply(4, 0, &b), 4), Err(EINVAL), "a byte past it");
    assert_eq!(quoted(&reply(4, 0, &0u32.to_le_bytes()), 4), Err(EINVAL), "empty");
    assert_eq!(quoted(&reply(4, -1, &[]), 4), Err(-1));
}
