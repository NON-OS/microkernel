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

//! Any bytes as the reply net.ip sends net.udp to a poll for a datagram,
//! through `poll_segment` of `capsule_net_udp/src/ip_client` as it ships,
//! over the stand-in nonos_libc: the poll asks once, for protocol 17, with
//! a header of the poll op and a one-byte payload; a reply is read only
//! under net.ip's magic and version and the poll op, its errno as
//! `poll.rs` names it, and a body of at least the addresses and protocol
//! within the buffer; and a segment is handed on only for protocol 17,
//! with the addresses and bytes at their places in the reply. A reply
//! shorter than a header or than the payload it declares is not checked.

#![no_main]

extern crate alloc;

use std::sync::{Arc, Mutex};

use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_net_udp/src/ip_client"]
mod ip_client {
    pub mod header;
    pub mod recv;
    pub mod seq;
    pub mod wire;
}

use ip_client::recv::{poll_segment, RecvError, UdpInbound};

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else { return };
    let mut reply = rest.to_vec();
    // Under the low bit the magic, version and op are net.ip's for a poll,
    // and under the next a zero errno, so the fuzzer reaches the body.
    if pick & 1 != 0 && reply.len() >= 8 {
        reply[..8].copy_from_slice(&[0x34, 0x50, 0x49, 0x4E, 1, 0, 5, 0]);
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
    let got = poll_segment(9);
    let asked = asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "one call");
    let q = &asked[0];
    assert!(q.len() == 21 && q[..8] == [0x34, 0x50, 0x49, 0x4E, 1, 0, 5, 0], "the poll asked");
    assert!(word(q, 12) != 0 && word(q, 16) == 1 && q[20] == 17, "an id and protocol 17");
    // The reply as net.udp's buffer holds it: no more than 20 + 9 + 1500 bytes.
    let r = &reply[..reply.len().min(1529)];
    // A reply shorter than a header, or than the payload it declares, is
    // left out here: `poll_segment` reads its whole buffer, not what came back.
    if r.len() < 20 {
        return;
    }
    let head = r[..6] == [0x34, 0x50, 0x49, 0x4E, 1, 0] && r[6..8] == [5, 0];
    let want = if !head {
        Err(RecvError::BadResponse)
    } else {
        let (errno, plen) = (u16::from_le_bytes([r[8], r[9]]), word(r, 16) as usize);
        match errno {
            8 => Err(RecvError::NoConfig),
            10 => Err(RecvError::Empty),
            n if n != 0 => Err(RecvError::Other(n)),
            _ if plen < 9 || 20 + plen > 1529 => Err(RecvError::BadResponse),
            _ if 20 + plen > r.len() => return,
            _ if r[28] != 17 => Err(RecvError::NotUdp),
            _ => {
                let (src, dst) = (r[20..24].try_into().unwrap(), r[24..28].try_into().unwrap());
                Ok(UdpInbound { src, dst, segment: r[29..20 + plen].to_vec() })
            }
        }
    };
    assert!(got == want, "a poll answered with {} bytes", r.len());
});
