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

//! `call`, `call_t` and `exchange`: one request in the shared 20-byte service header and the
//! reply checked for magic, op, errno and a length that fits what arrived.

use alloc::vec;

use nonos_libc::ipc_call;

pub const HDR: usize = 20;

pub fn call(port: u32, magic: u32, op: u16, body: &[u8], out: &mut [u8]) -> Result<usize, u16> {
    call_t(port, magic, op, body, out, 0)
}

/// Why a call failed. Kept apart because a status a service answers can
/// carry a meaning (net.udp refusing the route) that an unanswered call,
/// read as 15 by `call_t` for its older callers, must never be taken for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failed {
    Unanswered,
    Status(u16),
}

pub fn call_t(
    port: u32,
    magic: u32,
    op: u16,
    body: &[u8],
    out: &mut [u8],
    timeout_ms: u64,
) -> Result<usize, u16> {
    exchange(port, magic, op, body, out, timeout_ms).map_err(|f| match f {
        Failed::Unanswered => 15,
        Failed::Status(errno) => errno,
    })
}

pub fn exchange(
    port: u32,
    magic: u32,
    op: u16,
    body: &[u8],
    out: &mut [u8],
    timeout_ms: u64,
) -> Result<usize, Failed> {
    let mut req = vec![0u8; HDR + body.len()];
    write(&mut req, magic, op, body.len() as u32);
    req[HDR..].copy_from_slice(body);
    let mut resp = vec![0u8; HDR + out.len()];
    let n = ipc_call(port as u64, &req, &mut resp[..], timeout_ms);
    if n < 0 {
        return Err(Failed::Unanswered);
    }
    // Only the bytes net.core sent. The rest of `resp` is the zeros it was
    // made with, and a reply cut short must fail its length check rather
    // than have those zeros read as its payload.
    let got = (n as usize).min(resp.len());
    parse(magic, op, &resp[..got], out).map_err(Failed::Status)
}

fn write(out: &mut [u8], magic: u32, op: u16, len: u32) {
    out[0..4].copy_from_slice(&magic.to_le_bytes());
    out[4..6].copy_from_slice(&1u16.to_le_bytes());
    out[6..8].copy_from_slice(&op.to_le_bytes());
    out[8..12].fill(0);
    out[12..16].copy_from_slice(&1u32.to_le_bytes());
    out[16..20].copy_from_slice(&len.to_le_bytes());
}

fn parse(magic: u32, op: u16, resp: &[u8], out: &mut [u8]) -> Result<usize, u16> {
    if resp.len() < HDR || le32(resp, 0) != magic {
        return Err(4);
    }
    let got_op = u16::from_le_bytes([resp[6], resp[7]]);
    let errno = u16::from_le_bytes([resp[8], resp[9]]);
    let len = le32(resp, 16) as usize;
    if got_op != op || errno != 0 || HDR + len > resp.len() || len > out.len() {
        return Err(errno.max(4));
    }
    out[..len].copy_from_slice(&resp[HDR..HDR + len]);
    Ok(len)
}

fn le32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}
