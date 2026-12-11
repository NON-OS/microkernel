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

//! The reply the rx_reply target holds the OP_RX_PACKET handler to, whatever
//! it answers: its sizes and its header.

use super::*;

/// The smallest reply any handler sends: a header and a status.
pub const SHORT: usize = RESP_HDR_LEN + STATUS_LEN;
/// Where a handed-up frame starts, after its length.
pub const BODY: usize = SHORT + RX_PAYLOAD_PREFIX_LEN;
/// The reply buffer the server loop gives every handler.
pub const FULL: usize = SHORT + max(RX_PAYLOAD_PREFIX_LEN + MAX_ETHERNET_FRAME, STATS_PAYLOAD_LEN);
/// A slot handed back writes its index to RDT; this is never one.
pub const UNSET: u32 = 0xDEAD;
/// The process asking.
pub const ASKER: u32 = 7;

const fn max(a: usize, b: usize) -> usize {
    if a > b {
        a
    } else {
        b
    }
}

/// Any reply buffer size from the smallest reply to past the server.
pub fn reply_size(lo: u8, hi: u8) -> usize {
    SHORT + usize::from(u16::from_le_bytes([lo, hi])) % (FULL + 64 - SHORT)
}

/// The one reply the handler sent to `req` from a `size`-byte buffer, never
/// longer than that buffer, its header one the client reads, echoing the
/// request and naming exactly the bytes sent: its status, and what follows.
pub fn the_reply(req: &Request, size: usize) -> (i32, Vec<u8>) {
    let sent = replies();
    let [(to, reply)] = &sent[..] else { panic!("{} replies to one request", sent.len()) };
    assert_eq!(*to, ASKER, "the reply goes to the asker");
    assert!(reply.len() <= size, "a {}-byte reply from a {size}-byte buffer", reply.len());
    assert!(reply.len() >= SHORT, "a reply carries a header and a status");
    let got = decode_request(reply).expect("a header the client reads");
    assert_eq!((got.op, got.flags, got.request_id), (req.op, req.flags, req.request_id));
    assert_eq!(
        got.payload_len as usize,
        reply.len() - RESP_HDR_LEN,
        "the length is the bytes sent"
    );
    let status = i32::from_le_bytes(reply[RESP_HDR_LEN..SHORT].try_into().unwrap());
    (status, reply[SHORT..].to_vec())
}
