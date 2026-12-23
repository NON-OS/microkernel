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

//! Any bytes as the reply net.l2 sends the DHCP client to a poll for a
//! frame, through `poll_frame` of `capsule_net_dhcp/src/l2_client/rx.rs` as
//! it ships, over the stand-in nonos_libc: the poll asks once, with a header
//! of the poll op and no payload; a reply is read only under net.l2's magic
//! and version and the poll op, its errno as `rx.rs` names it and its frame
//! within the buffer; and the frame handed on is the bytes after the header
//! that the reply declares; a reply shorter than a header or than the
//! payload it declares is refused.

#![no_main]

extern crate alloc;

use std::sync::{Arc, Mutex};

use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_net_dhcp/src/l2_client"]
mod l2_client {
    mod header;
    pub mod rx;
    mod seq;
    mod wire;
}

use l2_client::rx::{poll_frame, RxError};

const HEAD: [u8; 8] = [0x00, 0x32, 0x4C, 0x4E, 1, 0, 5, 0];

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else { return };
    let mut reply = rest.to_vec();
    // Under the low bit the magic, version and op are net.l2's for a poll,
    // and under the next a zero errno, so the fuzzer reaches the frame.
    if pick & 1 != 0 && reply.len() >= 8 {
        reply[..8].copy_from_slice(&HEAD);
    }
    if pick & 2 != 0 && reply.len() >= 10 {
        reply[8..10].copy_from_slice(&[0, 0]);
    }
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (seen, answer) = (asked.clone(), reply.clone());
    nonos_libc::set_responder(move |_, req| {
        seen.lock().unwrap().push(req.to_vec());
        answer.clone()
    });
    let got = poll_frame(4);
    let asked = asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "one call");
    let q = &asked[0];
    assert!(q.len() == 20 && q[..8] == HEAD, "the poll asked");
    assert!(word(q, 12) != 0 && word(q, 16) == 0, "an id and no payload");
    // The reply as the client's buffer holds it: no more than 20 + 1514 bytes.
    let r = &reply[..reply.len().min(1534)];
    if r.len() < 20 {
        return assert_eq!(got, Err(RxError::BadResponse), "a reply short of a header");
    }
    let plen = word(r, 16) as usize;
    let want = match u16::from_le_bytes([r[8], r[9]]) {
        _ if r[..8] != HEAD => Err(RxError::BadResponse),
        8 => Err(RxError::Empty),
        5 => Err(RxError::NoLink),
        n if n != 0 => Err(RxError::Other(n)),
        _ if 20 + plen > 1534 => Err(RxError::BadResponse),
        _ if 20 + plen > r.len() => Err(RxError::BadResponse),
        _ => Ok(r[20..20 + plen].to_vec()),
    };
    assert_eq!(got, want, "a poll answered with {} bytes", r.len());
});
