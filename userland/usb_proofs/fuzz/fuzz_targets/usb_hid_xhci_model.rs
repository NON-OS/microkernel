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
//! The model of `usb_hid_xhci`: what a call to driver.xhci0 and the reads
//! after it give for a reply, worked from the reply bytes alone.

use crate::xhci::call::XhciClientError::{self, BadResponse, SendFailed};

pub fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}
/// The model of a call: status and data length from the reply as it lands
/// in a buffer of `room` bytes, zeros past what came.
pub fn call(reply: Option<&[u8]>, room: usize) -> (Vec<u8>, Result<(i32, usize), XhciClientError>) {
    let mut b = vec![0u8; room];
    let Some(r) = reply else { return (b, Err(SendFailed)) };
    let n = r.len().min(room);
    b[..n].copy_from_slice(&r[..n]);
    let ok = le32(&b, 0) == 0x4E58_4843 && b[4..6] == [1, 0];
    let head = (le32(&b, 20) as i32, le32(&b, 16).saturating_sub(4) as usize);
    (b, if ok { Ok(head) } else { Err(BadResponse) })
}

pub fn counted(
    b: &[u8],
    st: i32,
    dl: usize,
    at: usize,
    pre: usize,
    out: usize,
) -> Result<usize, XhciClientError> {
    let count = usize::from(u16::from_le_bytes([b[at], b[at + 1]]));
    if st != 0 || dl < pre || dl < pre + count || out < count {
        return Err(BadResponse);
    }
    Ok(count)
}
