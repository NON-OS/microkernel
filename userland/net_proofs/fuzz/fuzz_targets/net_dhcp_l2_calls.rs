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

//! Any bytes as the reply net.l2 sends the DHCP client to a MAC read, an
//! address set or a frame sent, through `read_mac`, `set_ip` and
//! `send_frame` of `capsule_net_dhcp/src/l2_client` as they ship, over the
//! stand-in nonos_libc: each call asks once, with a header of its op and its
//! body behind it (none, the address, the whole frame); a reply is read only
//! under net.l2's magic and version and the call's op, its errno refusing
//! the call; and a MAC is taken only from a reply declaring exactly six
//! bytes, those bytes. A reply shorter than the buffer it is read into is
//! not checked.

#![no_main]

extern crate alloc;

use std::sync::{Arc, Mutex};

use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_net_dhcp/src/l2_client"]
mod l2_client {
    mod header;
    pub mod mac;
    mod seq;
    pub mod set_ip;
    pub mod tx;
    mod wire;
}

use l2_client::mac::{read_mac, MacError};
use l2_client::set_ip::{set_ip, SetIpError};
use l2_client::tx::{send_frame, TxError};

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

fuzz_target!(|data: &[u8]| {
    let Some((&[pick, flen], rest)) = data.split_first_chunk::<2>() else { return };
    let op = [2u8, 7, 4][usize::from(pick % 3)];
    let head = [0x00, 0x32, 0x4C, 0x4E, 1, 0, op, 0];
    let mut reply = rest.to_vec();
    // Under bit 2 the magic, version and op are net.l2's for the call, and
    // under bit 3 a zero errno, so the fuzzer reaches the body.
    if pick & 4 != 0 && reply.len() >= 8 {
        reply[..8].copy_from_slice(&head);
    }
    if pick & 8 != 0 && reply.len() >= 10 {
        reply[8..10].copy_from_slice(&[0, 0]);
    }
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (seen, answer) = (asked.clone(), reply.clone());
    nonos_libc::set_responder(move |_, req| {
        seen.lock().unwrap().push(req.to_vec());
        answer.clone()
    });
    let ip = [10, pick, flen, 7];
    let frame: Vec<u8> = (0..usize::from(flen) * 6).map(|i| i as u8 ^ pick).collect();
    // Each error as one number: a bad response, a MAC refusal, or the errno
    // an address set or a send was refused with.
    const BAD: u32 = u32::MAX;
    const NO_MAC: u32 = u32::MAX - 1;
    let got = match op {
        2 => read_mac(3).map(|m| m.to_vec()).map_err(|e| {
            if e == MacError::BadResponse {
                BAD
            } else {
                NO_MAC
            }
        }),
        7 => set_ip(3, ip).map(|()| vec![]).map_err(|e| match e {
            SetIpError::Refused(n) => u32::from(n),
            _ => BAD,
        }),
        _ => send_frame(3, &frame).map(|()| vec![]).map_err(|e| match e {
            TxError::Refused(n) => u32::from(n),
            _ => BAD,
        }),
    };
    let asked = asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "one call");
    let q = &asked[0];
    let body: &[u8] = match op {
        2 => &[],
        7 => &ip,
        _ => &frame,
    };
    assert!(q[..8] == head && word(q, 12) != 0, "the call asked");
    assert!(word(q, 16) as usize == body.len() && q[20..] == *body, "the body behind the header");
    let cap = if op == 2 { 26 } else { 20 };
    let r = &reply[..reply.len().min(cap)];
    if r.len() < cap {
        return;
    }
    let (named, errno, plen) = (r[..8] == head, u16::from_le_bytes([r[8], r[9]]), word(r, 16));
    let magic = r[..6] == head[..6];
    let want = match op {
        // read_mac: a foreign header is a bad response, another op or an
        // errno a refusal, and a length other than six a bad response.
        2 if !magic => Err(BAD),
        2 if !named || errno != 0 => Err(NO_MAC),
        2 if plen != 6 => Err(BAD),
        2 => Ok(r[20..26].to_vec()),
        _ if !named => Err(BAD),
        _ if errno != 0 => Err(u32::from(errno)),
        _ => Ok(vec![]),
    };
    assert_eq!(got, want, "op {op} answered with {} bytes", r.len());
});
