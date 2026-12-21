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

//! Any bytes as a raw network request or reply: whatever a reader takes, its
//! writer makes again byte for byte, and whatever a writer makes reads back.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_raw_wire::*;

fn read_again(b: &[u8]) {
    if let Some(r) = parse(b) {
        assert_eq!(u32_at(b, 12), Some(r.body.len() as u32));
        let mut out = [0u8; MAX_REQUEST];
        let n = request(&mut out, r.op, r.rid, r.body).unwrap();
        assert_eq!(&out[..n], b);
    }
    let (op, rid) = (b.get(6..8), u32_at(b, 8));
    if let (Some(op), Some(rid)) = (op, rid) {
        let op = u16::from_le_bytes([op[0], op[1]]);
        if let Some((status, body)) = answer(b, op, rid) {
            let mut out = vec![0u8; b.len()];
            assert_eq!(reply(&mut out, op, rid, status, body), Some(b.len()));
            assert_eq!(out, b);
        }
    }
}

fn write_back(op: u16, rid: u32, room: usize, body: &[u8]) {
    let mut out = vec![0u8; room];
    match request(&mut out, op, rid, body) {
        Some(n) => {
            assert_eq!(n, HEADER + body.len());
            let back = parse(&out[..n]);
            if n <= MAX_REQUEST {
                assert_eq!(back, Some(Request { op, rid, body }));
            } else {
                assert_eq!(back, None);
            }
        }
        None => assert!(room < HEADER + body.len()),
    }
    let status = rid as i32;
    match reply(&mut out, op, rid, status, body) {
        Some(n) => assert_eq!(answer(&out[..n], op, rid), Some((status, body))),
        None => assert!(room < HEADER + 4 + body.len()),
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((h, b)) = data.split_first_chunk::<8>() else { return };
    if h[0] & 1 == 0 {
        read_again(b);
    } else {
        let room = u16::from_le_bytes([h[6], h[7]]) as usize % (MAX_REPLY + 64);
        write_back(
            u16::from_le_bytes([h[1], h[2]]),
            u32::from_le_bytes([h[2], h[3], h[4], h[5]]),
            room,
            b,
        );
    }
});
