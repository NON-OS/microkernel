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
//! Any body a client can send to WATCH, UNWATCH or ARM: the reads never

//! Any frame a client can send: the header decode never panics, agrees
//! with an independent reading of the same 20 bytes in the order the
//! checks are made, and the refusal reply names what the frame named.

#![no_main]

use libfuzzer_sys::fuzz_target;
use sockets_proofs::protocol::{E_BAD_LEN, E_BAD_MAGIC, E_BAD_VERSION, MAGIC};
use sockets_proofs::server::parse_req::{parse, refused};

fn le(b: &[u8]) -> u64 {
    b.iter().rev().fold(0, |n, &x| n << 8 | u64::from(x))
}

/// The header as the wire format reads it: magic, version, op, a
/// reserved word, request id, payload length.
fn model(data: &[u8]) -> Result<(u16, u32, &[u8]), u16> {
    let head = data.get(..20).ok_or(E_BAD_LEN)?;
    if le(&head[0..4]) != u64::from(MAGIC) {
        return Err(E_BAD_MAGIC);
    }
    if le(&head[4..6]) != 1 {
        return Err(E_BAD_VERSION);
    }
    let end = 20 + le(&head[16..20]) as usize;
    let payload = data.get(20..end).ok_or(E_BAD_LEN)?;
    Ok((le(&head[6..8]) as u16, le(&head[12..16]) as u32, payload))
}

fuzz_target!(|data: &[u8]| {
    let got = parse(data).map(|(req, payload)| (req.op, req.request_id, payload));
    assert_eq!(got, model(data));
    let named = refused(data);
    let want = data.get(..20).map_or((0, 0), |h| (le(&h[6..8]) as u16, le(&h[12..16]) as u32));
    assert_eq!((named.op, named.request_id), want);
});
