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

//! Any bytes as the DHCP server's OFFER and ACK to net.core's client, each
//! given the transaction id and card address of the message it answers so
//! it is read past the header: the client never panics on them, and a lease
//! it takes is of an address, router and resolver the replies carried.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_core_proofs::dhcp::exchange::{exchange, MAC};

/// `bytes` with the transaction id and card address of the message answered.
fn addressed(bytes: &[u8], xid: [u8; 4]) -> Vec<u8> {
    let mut m = bytes.to_vec();
    for (b, x) in m.iter_mut().skip(4).zip(xid) {
        *b = x;
    }
    for (b, x) in m.iter_mut().skip(28).zip(MAC) {
        *b = x;
    }
    m
}

fuzz_target!(|data: &[u8]| {
    let split = data.first().map_or(0, |&n| usize::from(n) * data.len() / 256);
    let (offer, ack) = data.split_at(split);
    let mut sent = Vec::new();
    let e = exchange(|s| {
        let m = addressed(if s.kind == 1 { offer } else { ack }, s.xid);
        sent.push(m.clone());
        vec![m]
    });
    if let Some(l) = e.lease {
        let carried = |ip: [u8; 4]| sent.iter().any(|m| m.windows(4).any(|w| w == ip));
        assert!(carried(l.address), "{l:?}");
        assert!(l.router.is_none_or(carried) && l.dns.is_none_or(carried), "{l:?}");
    }
});
