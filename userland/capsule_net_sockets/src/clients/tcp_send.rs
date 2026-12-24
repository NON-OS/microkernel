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

//! `offer`: writes to net.tcp in chunks of at most 1460 bytes until the
//! socket takes no more. What is left is the caller's to hold and offer
//! again (server/handlers/send_held.rs); nothing here waits for room.

use alloc::vec;

use super::envelope::call;

const MAGIC: u32 = 0x4E54_4350;
const SEND: u16 = 5;
/// The most net.tcp will take in one request, which is the MSS an Ethernet
/// link gives a segment.
const SEGMENT_MAX: usize = 1460;
const E_LEN: u16 = 4;

/// Offer `payload` from byte `sent` on, one chunk per request, until all of
/// it is taken or the socket takes nothing: the new count taken.
///
/// A whole buffer does not go over in one request: anything past what net.tcp
/// can receive in one message would be lost before it was parsed, which is
/// what a TLS record or a POST body larger than a segment looks like. The
/// count in the reply is kept, since a send buffer with partial room would
/// otherwise drop the remainder of a stream that cannot ask for it again.
pub fn offer(port: u32, handle: u32, payload: &[u8], mut sent: usize) -> Result<usize, u16> {
    while sent < payload.len() {
        let end = (sent + SEGMENT_MAX).min(payload.len());
        let took = send_chunk(port, handle, &payload[sent..end])?;
        if took == 0 {
            break;
        }
        sent += took;
    }
    Ok(sent)
}

/// Offer one chunk and report how much of it the socket took.
fn send_chunk(port: u32, handle: u32, chunk: &[u8]) -> Result<usize, u16> {
    let mut body = vec![0u8; 4 + chunk.len()];
    body[0..4].copy_from_slice(&handle.to_le_bytes());
    body[4..].copy_from_slice(chunk);
    // net.tcp replies with the count it accepted. Room has to be made for it,
    // or a delivered send comes back as a body length mismatch.
    let mut out = [0u8; 4];
    if call(port, MAGIC, SEND, &body, &mut out)? != 4 {
        return Err(E_LEN);
    }
    let took = u32::from_le_bytes(out) as usize;
    if took > chunk.len() {
        return Err(E_LEN);
    }
    Ok(took)
}
