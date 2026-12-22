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

//! Any bytes as the reply a driver capsule sends a client in the kernel,
//! read by the v1 frame decoder every such client shares as it ships
//! (`services/lifecycle/transport/frame.rs`): a reply is taken only under
//! the magic and version asked, with a payload of its status and at most the
//! most body bytes, all inside what came back; its fields are the bytes at
//! their places; and a reply framed by those fields reads back the same.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/services/lifecycle/transport/frame.rs"]
mod frame;
use frame::{decode_v1_response, FRAME_HDR_LEN};

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fuzz_target!(|data: &[u8]| {
    let Some((ask, buf)) = data.split_first_chunk::<8>() else { return };
    // The magic and version asked, or, under the low bit of the first byte,
    // the reply's own, so the fuzzer reaches the body without guessing them.
    let own = ask[0] & 1 == 1 && buf.len() >= 6;
    let (magic, version) = match own {
        true => (word(buf, 0), u16::from_le_bytes([buf[4], buf[5]])),
        false => (word(ask, 0), u16::from_le_bytes([ask[4], ask[5]])),
    };
    let max_payload = u32::from(u16::from_le_bytes([ask[6], ask[7]]));
    let Some(r) = decode_v1_response(buf, magic, version, max_payload) else { return };
    assert_eq!((word(buf, 0), u16::from_le_bytes([buf[4], buf[5]])), (magic, version));
    let payload = word(buf, 16) as usize;
    assert!((4..=max_payload as usize + 4).contains(&payload), "a payload of {payload}");
    assert!(buf.len() >= FRAME_HDR_LEN + payload, "a payload past what came back");
    assert_eq!(r.body, &buf[FRAME_HDR_LEN + 4..FRAME_HDR_LEN + payload], "the body");
    assert_eq!(r.status, word(buf, FRAME_HDR_LEN) as i32, "the status");
    assert_eq!((r.op, r.request_id), (u16::from_le_bytes([buf[6], buf[7]]), word(buf, 12)));
    let mut again = buf[..FRAME_HDR_LEN].to_vec();
    again.extend_from_slice(&r.status.to_le_bytes());
    again.extend_from_slice(r.body);
    let b = decode_v1_response(&again, magic, version, max_payload).expect("framed, read back");
    assert!(b.op == r.op && b.request_id == r.request_id && b.status == r.status);
    assert_eq!(b.body, r.body, "framed, read back");
});
