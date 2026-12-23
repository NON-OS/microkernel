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

//! Any bytes as a frame in the inbox of driver.usb_msc0. A frame is taken
//! only with the magic and version of the wire and a payload length that
//! names exactly the bytes after the header, its fields read from their
//! offsets and its body that tail; a frame refused is still answered under
//! the op, flags and request id it names, or zeros when it is too short to
//! name them.

#![no_main]

use libfuzzer_sys::fuzz_target;
use usb_msc_proofs::protocol::{parse, refused, HDR_LEN};

fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fuzz_target!(|buf: &[u8]| {
    let framed = buf.len() >= HDR_LEN
        && le32(buf, 0) == 0x4E55_4D53
        && le16(buf, 4) == 1
        && le32(buf, 16) as usize == buf.len() - HDR_LEN;
    let r = refused(buf);
    match parse(buf) {
        Some((req, body)) => {
            assert!(framed);
            assert_eq!(body, &buf[HDR_LEN..]);
            assert_eq!((req.op, req.flags, req.request_id), (r.op, r.flags, r.request_id));
        }
        None => assert!(!framed),
    }
    if buf.len() >= HDR_LEN {
        assert_eq!((r.op, r.flags, r.request_id), (le16(buf, 6), le16(buf, 8), le32(buf, 12)));
    } else {
        assert_eq!((r.op, r.flags, r.request_id), (0, 0, 0));
    }
});
