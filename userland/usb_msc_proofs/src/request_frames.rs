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

//! The frames a client can put in the inbox of driver.usb_msc0, built by
//! hand, and what must hold of the driver's answer to any one of them.

extern crate alloc;

use crate::protocol::{
    parse, refused, response_header, write_status, Request, E_INVAL, HDR_LEN, STATUS_LEN,
};

use alloc::vec::Vec;

pub(crate) const MAGIC: u32 = 0x4E55_4D53;
pub(crate) const VERSION: u16 = 1;
/// The longest body the driver's receive buffer holds after the header.
pub(crate) const BODY_MAX: usize = crate::protocol::BLK_HEADER_LEN + crate::protocol::BLK_MAX_BYTES;
/// The last op the driver knows.
pub(crate) const LAST_OP: u16 = crate::protocol::OP_BLK_FLUSH;

pub(crate) fn xorshift(s: &mut u64) -> u64 {
    let mut x = *s;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *s = x;
    x
}

pub(crate) fn frame(
    op: u16,
    flags: u16,
    request_id: u32,
    payload_len: u32,
    body: &[u8],
) -> Vec<u8> {
    let mut f = Vec::with_capacity(HDR_LEN + body.len());
    f.extend_from_slice(&MAGIC.to_le_bytes());
    f.extend_from_slice(&VERSION.to_le_bytes());
    f.extend_from_slice(&op.to_le_bytes());
    f.extend_from_slice(&flags.to_le_bytes());
    f.extend_from_slice(&[0, 0]);
    f.extend_from_slice(&request_id.to_le_bytes());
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

/// What must hold for any input. Returns whether it decoded.
pub(crate) fn check(buf: &[u8]) -> bool {
    if let Some((req, body)) = parse(buf) {
        assert!(buf.len() >= HDR_LEN);
        assert_eq!((le32(buf, 0), le16(buf, 4)), (MAGIC, VERSION));
        assert_eq!(
            (req.op, req.flags, req.request_id),
            (le16(buf, 6), le16(buf, 8), le32(buf, 12))
        );
        assert_eq!(body.len() as u64, u64::from(le32(buf, 16)));
        assert_eq!(body, &buf[HDR_LEN..], "the body is the rest of the frame");
        return true;
    }
    let req: Request = refused(buf);
    let echo =
        if buf.len() >= HDR_LEN { (le16(buf, 6), le16(buf, 8), le32(buf, 12)) } else { (0, 0, 0) };
    assert_eq!((req.op, req.flags, req.request_id), echo, "the refusal names its request");
    let mut tx = vec![0u8; HDR_LEN + BODY_MAX];
    response_header(&mut tx, &req, STATUS_LEN as u32);
    write_status(&mut tx, E_INVAL);
    let reply = &tx[..HDR_LEN + STATUS_LEN];
    assert_eq!((le32(reply, 0), le16(reply, 4)), (MAGIC, VERSION));
    assert_eq!(
        (le16(reply, 6), le32(reply, 12), le32(reply, 16)),
        (req.op, req.request_id, STATUS_LEN as u32)
    );
    assert_eq!(le32(reply, HDR_LEN) as i32, E_INVAL);
    false
}
