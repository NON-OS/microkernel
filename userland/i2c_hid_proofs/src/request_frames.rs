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

//! The frames a client can put in the inbox of driver.i2c_hid0, built by
//! hand, and what must hold of the driver's answer to any one of them.

extern crate alloc;

use crate::protocol::{parse, refused, response, E_INVAL, HDR_LEN};

use alloc::vec::Vec;

pub(crate) const MAGIC: u32 = 0x4E48_4944;
pub(crate) const VERSION: u16 = 1;
/// The longest body the driver's receive buffer holds after the header.
pub(crate) const BODY_MAX: usize = crate::protocol::IPC_PAYLOAD_MAX;
/// The last op the driver knows.
pub(crate) const LAST_OP: u16 = crate::protocol::OP_DESCRIPTOR;

pub(crate) fn xorshift(s: &mut u64) -> u64 {
    let mut x = *s;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *s = x;
    x
}

pub(crate) fn frame(op: u16, request_id: u32, payload_len: u32, body: &[u8]) -> Vec<u8> {
    let mut f = Vec::with_capacity(HDR_LEN + body.len());
    f.extend_from_slice(&MAGIC.to_le_bytes());
    f.extend_from_slice(&VERSION.to_le_bytes());
    f.extend_from_slice(&op.to_le_bytes());
    f.extend_from_slice(&u64::from(request_id).to_le_bytes());
    f.extend_from_slice(&payload_len.to_le_bytes());
    f.extend_from_slice(body);
    f
}

pub(crate) fn le16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

pub(crate) fn le32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

pub(crate) fn le64(b: &[u8], off: usize) -> u64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[off..off + 8]);
    u64::from_le_bytes(a)
}

/// What must hold for any input. Returns whether it decoded.
pub(crate) fn check(buf: &[u8]) -> bool {
    if let Some((req, body)) = parse(buf) {
        assert!(buf.len() >= HDR_LEN && le32(buf, 0) == MAGIC && le16(buf, 4) == VERSION);
        assert_eq!((req.op, req.request_id), (le16(buf, 6), le64(buf, 8)));
        let len = le32(buf, 16) as usize;
        assert_eq!(body, &buf[HDR_LEN..HDR_LEN + len], "the body is what the length names");
        return true;
    }
    let req = refused(buf);
    let echo = if buf.len() >= HDR_LEN { (le16(buf, 6), le64(buf, 8)) } else { (0, 0) };
    assert_eq!((req.op, req.request_id), echo, "the refusal names its request");
    let mut tx = vec![0u8; HDR_LEN + BODY_MAX];
    let n = response(req.op, req.request_id, E_INVAL, &[], &mut tx);
    assert_eq!(n, HDR_LEN + 4, "a header and a status");
    let reply = &tx[..n];
    assert_eq!((le32(reply, 0), le16(reply, 4), le16(reply, 6)), (MAGIC, VERSION, req.op));
    assert_eq!((le64(reply, 8), le32(reply, 16)), (req.request_id, 4));
    assert_eq!(le32(reply, HDR_LEN) as i32, E_INVAL);
    false
}
