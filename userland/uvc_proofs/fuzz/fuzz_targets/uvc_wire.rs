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
//! Any bytes as a request on the camera wire, and as the status and data of
//! a reply. A request is taken only with the magic and version of the wire
//! and a payload length that fits in the bytes after the header, its body
//! exactly that many bytes; a reply of any status and data decodes back as
//! the op and id it answers, its body the status and as much of the data as
//! one chunk of a frame and its header carry.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_driver_uvc/src/wire.rs"]
mod wire;

use wire::{decode, reply, Request, CHUNK, HDR_LEN, REPLY_MAX};

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fuzz_target!(|buf: &[u8]| {
    let fits = buf.len() >= HDR_LEN
        && le32(buf, 0) == 0x4E55_5643
        && buf[4..6] == [1, 0]
        && le32(buf, 16) as usize <= buf.len() - HDR_LEN;
    match decode(buf) {
        Some((req, body)) => {
            assert!(fits);
            assert_eq!(body, &buf[HDR_LEN..HDR_LEN + le32(buf, 16) as usize]);
            assert_eq!((req.op, req.id), (u16::from_le_bytes([buf[6], buf[7]]), le32(buf, 12)));
        }
        None => assert!(!fits),
    }
    let Some((head, data)) = buf.split_first_chunk::<10>() else { return };
    let req = Request { op: u16::from_le_bytes([head[0], head[1]]), id: le32(head, 2) };
    let status = le32(head, 6) as i32;
    let mut tx = [0u8; REPLY_MAX];
    let n = reply(&mut tx, &req, status, data);
    let kept = data.len().min(12 + CHUNK);
    assert_eq!(n, HDR_LEN + 4 + kept);
    let (back, body) = decode(&tx[..n]).expect("a reply decodes");
    assert_eq!((back.op, back.id), (req.op, req.id));
    assert_eq!(body[..4], status.to_le_bytes());
    assert_eq!(&body[4..], &data[..kept]);
});
