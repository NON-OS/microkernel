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

//! Any bytes as the reply net.udp sends the clock to a receive for the
//! datagram an NTP server answered, through `recv_from` of
//! `capsule_net_ntp/src/udp_client/recv.rs` as it ships, over the stand-in
//! nonos_libc: the receive asks once for the local port, with a header of
//! the receive op and a two-byte payload; a reply is read only under
//! net.udp's magic and version and the receive op, its errno as `recv.rs`
//! names it, with the source and port inside the buffer; and the datagram
//! handed on is its source, port and the bytes after them the reply
//! declares; a reply shorter than a header or than the payload it declares
//! is refused.

#![no_main]

extern crate alloc;

use std::sync::{Arc, Mutex};

use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_net_ntp/src/udp_client"]
mod udp_client {
    mod call;
    mod header;
    pub mod recv;
}

use udp_client::recv::{recv_from, UdpDatagram, UdpRecvError};

const HEAD: [u8; 8] = [0x50, 0x44, 0x55, 0x4E, 1, 0, 5, 0];

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

fuzz_target!(|data: &[u8]| {
    let Some((&[pick, p0, p1], rest)) = data.split_first_chunk::<3>() else { return };
    let mut reply = rest.to_vec();
    // Under the low bit the magic, version and op are net.udp's for a
    // receive, and under the next a zero errno, so the fuzzer reaches the
    // datagram.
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
    let local = u16::from_le_bytes([p0, p1]);
    let got = recv_from(6, local);
    let asked = asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "one call");
    let q = &asked[0];
    assert!(q.len() == 22 && q[..8] == HEAD && word(q, 16) == 2, "the receive asked");
    assert_eq!(q[20..22], local.to_le_bytes(), "the local port asked for");
    // The reply as the clock's buffer holds it: no more than 20 + 6 + 512.
    let r = &reply[..reply.len().min(538)];
    if r.len() < 20 {
        return assert!(got == Err(UdpRecvError::BadResponse), "a reply short of a header");
    }
    let len = word(r, 16) as usize;
    let want = match u16::from_le_bytes([r[8], r[9]]) {
        _ if r[..8] != HEAD => Err(UdpRecvError::BadResponse),
        8 => Err(UdpRecvError::Empty),
        n if n != 0 || len < 6 => Err(UdpRecvError::Refused(n)),
        _ if 20 + len > 538 => Err(UdpRecvError::BadResponse),
        _ if 20 + len > r.len() => Err(UdpRecvError::BadResponse),
        _ => Ok(UdpDatagram {
            src: r[20..24].try_into().unwrap(),
            src_port: u16::from_le_bytes([r[24], r[25]]),
            payload: r[26..20 + len].to_vec(),
        }),
    };
    assert!(got == want, "a receive answered with {} bytes", r.len());
});
