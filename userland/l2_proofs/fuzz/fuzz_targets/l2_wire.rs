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

//! Any bytes as a request to net.l2 and as the reply its NIC driver sends
//! to a receive, through the request decode of `protocol/decode.rs` and the
//! receive of `nic_client/rx` as they ship, over the stand-in nonos_libc: a
//! request is taken exactly when its magic, version and declared payload
//! hold, and then its fields and payload are the bytes at their places, as
//! a refused one names the same op and request id; a receive asks once
//! with a header of the receive op and no payload, takes a frame only from
//! a reply of the receive op under the magic and version that holds a zero
//! status and the whole frame it declares, and reads a nonzero status as
//! no frame.

#![no_main]

extern crate alloc;

use std::sync::{Arc, Mutex};

use l2_proofs::protocol::{parse, refused, E_BAD_LEN, HDR_LEN};
use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_net_l2/src/nic_client"]
mod nic_client {
    mod header;
    pub mod rx;
    mod seq;
    pub mod wire;
}

use nic_client::rx::{poll_frame, RxError};
use nic_client::wire::{NIC_MAGIC, NIC_VERSION, OP_RX_PACKET};

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

fn request(b: &[u8]) {
    let got = parse(b);
    let fits = b.len() >= HDR_LEN && b.len() >= HDR_LEN + word(b, 16) as usize;
    let named = b.len() >= HDR_LEN && word(b, 0) == 0x4E4C_3200 && b[4..6] == [1, 0];
    assert_eq!(got.is_ok(), fits && named, "a request of {} bytes", b.len());
    if b.len() < HDR_LEN {
        assert!(matches!(got, Err(E_BAD_LEN)), "a short request");
    }
    let r = refused(b);
    let (op, id) =
        if b.len() >= HDR_LEN { (u16::from_le_bytes([b[6], b[7]]), word(b, 12)) } else { (0, 0) };
    assert_eq!((r.op, r.request_id), (op, id), "the op and id a refusal names");
    if let Ok((q, payload)) = got {
        assert_eq!((q.op, q.request_id), (op, id), "the op and id");
        assert_eq!(payload, &b[HDR_LEN..HDR_LEN + word(b, 16) as usize], "the payload");
    }
}

fn receive(reply: &[u8]) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (seen, answer) = (asked.clone(), reply.to_vec());
    nonos_libc::set_responder(move |_, req| {
        seen.lock().unwrap().push(req.to_vec());
        answer.clone()
    });
    let got = poll_frame(7);
    let asked = asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "one call");
    let q = &asked[0];
    assert!(
        q.len() == 20 && word(q, 0) == NIC_MAGIC && q[4..8] == [1, 0, 5, 0],
        "the receive asked"
    );
    assert!(word(q, 12) != 0 && word(q, 16) == 0, "a request id and no payload");
    // The reply as the driver's buffer holds it: no more than 1554 bytes.
    let r = &reply[..reply.len().min(20 + 8 + 12 + 1514)];
    let head = r.len() >= 20 && word(r, 0) == NIC_MAGIC && r[4..6] == NIC_VERSION.to_le_bytes();
    let head = head && u16::from_le_bytes([r[6], r[7]]) == OP_RX_PACKET;
    let plen = if r.len() >= 20 { word(r, 16) } else { 0 };
    let status = (head && plen >= 4 && r.len() >= 24).then(|| word(r, 20));
    let want = match status {
        None => Err(RxError::BadResponse),
        Some(s) if s != 0 => Err(RxError::Empty),
        Some(_) if plen < 8 || r.len() < 28 => Err(RxError::BadResponse),
        Some(_) => match r.get(28..28 + word(r, 24) as usize) {
            Some(frame) => Ok(frame.to_vec()),
            None => Err(RxError::BadResponse),
        },
    };
    assert!(got == want, "a receive of a {}-byte reply", r.len());
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else { return };
    let mut bytes = rest.to_vec();
    // Under the low bit the magic, version and op are the ones asked, so the
    // fuzzer reaches the length, status and frame without guessing them.
    if pick & 1 != 0 && bytes.len() >= 8 {
        let magic = if pick & 2 != 0 { NIC_MAGIC } else { 0x4E4C_3200 };
        bytes[..8].copy_from_slice(&[&magic.to_le_bytes()[..], &[1, 0, 5, 0]].concat());
    }
    // Under bit 2 a reply holds a zero status and a frame to its end.
    if pick & 4 != 0 && bytes.len() >= 28 {
        let frame = (bytes.len() - 28) as u32;
        bytes[16..28]
            .copy_from_slice(&[(frame + 8).to_le_bytes(), [0; 4], frame.to_le_bytes()].concat());
    }
    match pick & 2 != 0 {
        true => receive(&bytes),
        false => request(&bytes),
    }
});
