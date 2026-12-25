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

//! Request ids and the v1 frame a request and its reply travel in.

use super::alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};

/// Bump a per-capsule request-id counter, skipping zero so `0` means none in
/// flight; each capsule `seq` module owns its own, so none contend.
pub fn next_request_id(seq: &AtomicU32) -> u32 {
    let v = seq.fetch_add(1, Ordering::Relaxed);
    if v == 0 {
        seq.fetch_add(1, Ordering::Relaxed)
    } else {
        v
    }
}

/// Wire header for the v1 capsule framing. 20 bytes, little-endian:
/// magic[0..4], version[4..6], op[6..8], flags[8..10], reserved[10..12],
/// request_id[12..16], payload_len[16..20]. The crypto, entropy, and
/// vfs capsules all use this layout; each picks its own `magic` and
/// `max_payload`.
pub const FRAME_HDR_LEN: usize = 20;

pub fn encode_request(
    magic: u32,
    version: u16,
    op: u16,
    flags: u16,
    request_id: u32,
    body: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_HDR_LEN + body.len());
    put_request(&mut out, magic, version, op, flags, request_id, body);
    out
}

/// The frame `encode_request` makes, or None when the heap cannot hold it.
pub fn try_encode_request(
    magic: u32,
    version: u16,
    op: u16,
    flags: u16,
    request_id: u32,
    body: &[u8],
) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    out.try_reserve_exact(FRAME_HDR_LEN + body.len()).ok()?;
    put_request(&mut out, magic, version, op, flags, request_id, body);
    Some(out)
}

/// The header and `body` of a request, into `out`, which holds room for both.
fn put_request(
    out: &mut Vec<u8>,
    magic: u32,
    version: u16,
    op: u16,
    flags: u16,
    request_id: u32,
    body: &[u8],
) {
    let payload_len = body.len() as u32;
    out.extend_from_slice(&magic.to_le_bytes());
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&request_id.to_le_bytes());
    out.extend_from_slice(&payload_len.to_le_bytes());
    out.extend_from_slice(body);
}

pub fn decode_v1_response<'a>(
    buf: &'a [u8],
    magic: u32,
    version: u16,
    max_payload: u32,
) -> Option<DecodedResponse<'a>> {
    if buf.len() < FRAME_HDR_LEN + 4 {
        return None;
    }
    let m = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
    if m != magic {
        return None;
    }
    let v = u16::from_le_bytes([buf[4], buf[5]]);
    if v != version {
        return None;
    }
    let op = u16::from_le_bytes([buf[6], buf[7]]);
    let request_id = u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]);
    let payload_len = u32::from_le_bytes([buf[16], buf[17], buf[18], buf[19]]);
    if payload_len > max_payload + 4 {
        return None;
    }
    let total = FRAME_HDR_LEN.saturating_add(payload_len as usize);
    if buf.len() < total || (payload_len as usize) < 4 {
        return None;
    }
    let status = i32::from_le_bytes(buf[FRAME_HDR_LEN..FRAME_HDR_LEN + 4].try_into().ok()?);
    let body = &buf[FRAME_HDR_LEN + 4..total];
    Some(DecodedResponse { op, request_id, status, body })
}

pub struct DecodedResponse<'a> {
    pub op: u16,
    pub request_id: u32,
    pub status: i32,
    pub body: &'a [u8],
}

pub struct ResponseBytes {
    pub status: i32,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportError {
    Dead,
    Stale,
    TransportFailure,
    ProtocolMismatch,
}
