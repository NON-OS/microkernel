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

//! A mirror that never ends its header is cut at HEADER_MAX, not read to
//! the whole limit of the reply with the header looked for again on each read
//! (NKA-2026-121).

use super::script::Script;
use crate::install::http_reply::{body, complete, framing, HEADER_MAX};
use crate::install::route_read::read::CHUNK;
use crate::install::route_read::{read_reply, Reply};

const OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n";

fn reply(pad: usize) -> Vec<u8> {
    let mut r = [OK, b"X: "].concat();
    r.extend(core::iter::repeat_n(b'x', pad));
    r.extend_from_slice(b"\r\n\r\nhi");
    r
}

#[test]
fn a_header_ends_within_the_limit_or_not_at_all() {
    for pad in [0, 100, HEADER_MAX - OK.len() - 7, HEADER_MAX - OK.len() - 6] {
        let r = reply(pad);
        let fits = OK.len() + 3 + pad + 4 <= HEADER_MAX;
        assert_eq!(framing(&r).is_some(), fits, "{pad}");
        assert!(complete(&r));
        assert_eq!(body(r), fits.then(|| b"hi".to_vec()), "{pad}");
    }
}

#[test]
fn a_reply_with_no_header_end_is_done_at_the_limit_and_is_nothing() {
    for len in [0, 1, HEADER_MAX - 1] {
        assert!(!complete(&vec![b'x'; len]), "{len}");
    }
    for len in [HEADER_MAX, HEADER_MAX + 1, 4 * HEADER_MAX] {
        let r = vec![b'x'; len];
        assert!(complete(&r) && framing(&r).is_none(), "{len}");
        assert_eq!(body(r), None);
    }
}

#[test]
fn a_mirror_streaming_no_header_is_read_no_further_than_the_limit_and_a_chunk() {
    let pieces = (0..(8 << 20) / CHUNK).map(|_| Ok(vec![b'x'; CHUNK])).collect();
    let mut s = Script::new(pieces);
    let Reply::Got(raw) = read_reply(&mut s, 8 << 20, &complete) else { panic!("bytes came") };
    assert!(raw.len() < HEADER_MAX + CHUNK, "{}", raw.len());
    assert_eq!(body(raw), None);
}
