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
//! Any bytes as a frame in the inbox of the i2c-HID driver. A frame is taken
//! only with the magic and version of the wire and a payload length that
//! fits in the bytes after the header, its body exactly that many bytes from
//! the header on; a frame refused is still answered under the op and request
//! id it names, or zeros when it is too short to name them. What a receive
//! that returned any count left is never past the buffer, and none when the
//! count is negative.

#![no_main]

use i2c_hid_proofs::protocol::{parse, received, refused, HDR_LEN};
use libfuzzer_sys::fuzz_target;

fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn le64(b: &[u8], at: usize) -> u64 {
    u64::from(le32(b, at)) | u64::from(le32(b, at + 4)) << 32
}

fuzz_target!(|buf: &[u8]| {
    let fits = buf.len() >= HDR_LEN
        && le32(buf, 0) == 0x4E48_4944
        && le16(buf, 4) == 1
        && le32(buf, 16) as usize <= buf.len() - HDR_LEN;
    let r = refused(buf);
    match parse(buf) {
        Some((req, body)) => {
            assert!(fits);
            assert_eq!(body, &buf[HDR_LEN..HDR_LEN + le32(buf, 16) as usize]);
            assert_eq!((req.op, req.request_id), (r.op, r.request_id));
        }
        None => assert!(!fits),
    }
    if buf.len() >= HDR_LEN {
        assert_eq!((r.op, r.request_id), (le16(buf, 6), le64(buf, 8)));
    } else {
        assert_eq!((r.op, r.request_id), (0, 0));
    }
    let n = buf.first().map_or(0, |&b| i64::from(b as i8) * 8);
    for n in [n, i64::MIN, i64::MAX] {
        let got = received(buf, n);
        let want = if n < 0 { 0 } else { (n as usize).min(buf.len()) };
        assert_eq!(got, &buf[..want]);
    }
});
