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

//! Any bytes as a whole HTTP/1.1 response, and any bytes as a body sent
//! chunked. Reading never panics; a response taken is a final one, with its
//! header names lowercased and a body no longer than what arrived; a
//! Content-Length body is exactly that many bytes of what follows the head;
//! and a body chunked here, in chunk sizes the input picks, reads back whole.
//! The first byte picks a head written well formed in front of the rest, so
//! mutations reach the body readers behind the status line and the fields.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_http::parse_response;

const HEADS: [&[u8]; 3] = [
    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n",
    b"HTTP/1.1 103 Early Hints\r\nLink: </a>\r\n\r\nHTTP/1.1 200 OK\r\n\r\n",
    b"HTTP/1.1 200 OK\r\nContent-Length: ",
];

fn read(raw: &[u8]) {
    let Ok(r) = parse_response(raw) else { return };
    assert!(!(100..200).contains(&r.status) || r.status == 101, "an interim answer taken");
    assert!(r.body.len() <= raw.len());
    for (name, _) in &r.headers {
        assert!(!name.bytes().any(|b| b.is_ascii_uppercase()), "a field name kept in capitals");
    }
}

/// `body` sent chunked, each chunk as long as the next size byte names.
fn chunked(sizes: &[u8], body: &[u8]) -> Vec<u8> {
    let mut out = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec();
    let (mut at, mut k) = (0usize, 0usize);
    while at < body.len() {
        let n = usize::from(sizes.get(k).copied().unwrap_or(255)).max(1).min(body.len() - at);
        out.extend_from_slice(format!("{n:x}\r\n").as_bytes());
        out.extend_from_slice(&body[at..at + n]);
        out.extend_from_slice(b"\r\n");
        (at, k) = (at + n, k + 1);
    }
    out.extend_from_slice(b"0\r\n\r\n");
    out
}

fuzz_target!(|data: &[u8]| {
    read(data);
    let Some((&mode, rest)) = data.split_first() else { return };
    match usize::from(mode) % 4 {
        3 => {
            let split = rest.len().min(usize::from(rest.first().copied().unwrap_or(0)));
            let (sizes, body) = rest.split_at(split);
            let r =
                parse_response(&chunked(sizes, body)).ok().expect("a chunked body did not read");
            assert_eq!(r.body, body);
        }
        2 => {
            let want = rest.len() / 2;
            let mut raw = HEADS[2].to_vec();
            raw.extend_from_slice(format!("{want}\r\n\r\n").as_bytes());
            raw.extend_from_slice(rest);
            let r = parse_response(&raw).ok().expect("a Content-Length response did not read");
            assert_eq!(r.body, &rest[..want]);
        }
        i => read(&[HEADS[i], rest].concat()),
    }
});
