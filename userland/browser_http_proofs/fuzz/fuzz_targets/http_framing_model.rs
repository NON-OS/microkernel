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

//! A response built from the input, so what it must frame to is known:
//! a status line, a Content-Length or chunked body against the body that
//! came, a second length that agrees or does not, chunk sizes cut from
//! the input, and other fields that must not move the framing. The
//! framing, the body read and the refusal are each held to the model.

#![no_main]

use browser_http_proofs::browser::http::response::refusal::Refusal;
use browser_http_proofs::browser::http::response::{frame_len, is_complete, read};
use libfuzzer_sys::fuzz_target;

/// Field lines that must not touch the framing, picked by the input.
const OTHER: [&str; 6] = [
    "Server: x\r\n",
    "X-Content-Length: 9\r\n",
    "Connection: keep-alive\r\n",
    "Cache-Control: no-store, max-age=0\r\n",
    "Folded: a\r\n b\r\n",
    "Set-Cookie: a=b; Path=/\r\n",
];

fuzz_target!(|data: &[u8]| {
    let [mode, pick, at, n, rest @ ..] = data else { return };
    let mut head = String::from("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\n");
    for (i, f) in OTHER.iter().enumerate() {
        if pick & (1 << i) != 0 {
            head.push_str(f);
        }
    }
    let body_at = |h: &str| h.len() + 2;
    match mode % 3 {
        // Content-Length, the body as long as it came.
        0 => {
            let declared = usize::from(*n);
            head.push_str(&format!("Content-Length: {declared}\r\n"));
            let second = match pick >> 6 {
                1 => Some(declared),
                2 => Some(declared + 1 + usize::from(*at)),
                _ => None,
            };
            if let Some(v) = second {
                head.push_str(&format!("Content-Length: {v}\r\n"));
            }
            let raw = build(&head, rest);
            let start = body_at(&head);
            if second.is_some_and(|v| v != declared) {
                assert_eq!(read(&raw).err(), Some(Refusal::BadLength));
                assert_eq!(frame_len(&raw), None);
                return;
            }
            if rest.len() >= declared {
                assert_eq!(frame_len(&raw), Some(start + declared));
                assert_eq!(read(&raw).ok().map(|r| r.body), Some(rest[..declared].to_vec()));
            } else {
                assert_eq!(frame_len(&raw), None);
                assert!(!is_complete(&raw));
                let short = Refusal::Short { got: rest.len(), declared: Some(declared as u64) };
                assert_eq!(read(&raw).err(), Some(short));
            }
        }
        // Chunked, the data cut into chunks of sizes the input gives.
        1 => {
            head.push_str("Transfer-Encoding: chunked\r\n");
            let size = usize::from(*n % 17) + 1;
            let mut body = Vec::new();
            for piece in rest.chunks(size) {
                body.extend_from_slice(format!("{:x}\r\n", piece.len()).as_bytes());
                body.extend_from_slice(piece);
                body.extend_from_slice(b"\r\n");
            }
            body.extend_from_slice(b"0\r\n\r\n");
            let whole = build(&head, &body);
            let start = body_at(&head);
            assert_eq!(frame_len(&whole), Some(start + body.len()));
            assert_eq!(read(&whole).ok().map(|r| r.body), Some(rest.to_vec()));
            // Any cut before the end is short; never framed, never refused.
            let cut = start + usize::from(*at) % body.len();
            assert_eq!(frame_len(&whole[..cut]), None);
            assert!(matches!(read(&whole[..cut]), Err(Refusal::Short { declared: None, .. })));
            // A size line made unreadable is refused, whatever follows.
            let mut bad = whole.clone();
            bad[start] = b'g';
            assert_eq!(read(&bad).err(), Some(Refusal::BadChunks));
        }
        // No length at all: read to the close, never framed.
        _ => {
            let raw = build(&head, rest);
            assert_eq!(frame_len(&raw), None);
            assert!(!is_complete(&raw));
            assert_eq!(read(&raw).ok().map(|r| r.body), Some(rest.to_vec()));
        }
    }
});

fn build(head: &str, body: &[u8]) -> Vec<u8> {
    let mut raw = head.as_bytes().to_vec();
    raw.extend_from_slice(b"\r\n");
    raw.extend_from_slice(body);
    raw
}
