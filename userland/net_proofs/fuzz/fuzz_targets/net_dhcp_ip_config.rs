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

//! Any lease and any bytes as the reply net.ip sends the DHCP client to the
//! lease it installs or clears, through `apply_lease` and `clear_lease` of
//! `capsule_net_dhcp/src/ip_client/set_config.rs` as they ship, over the
//! stand-in nonos_libc: each asks once, with a header of the set-config op
//! and a nine-byte body of the address, prefix and gateway (all zero for a
//! clear); a reply is read only under net.ip's magic and version and that
//! op; and its errno refuses the lease. A reply shorter than a header is
//! not checked.

#![no_main]

use std::sync::{Arc, Mutex};

use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_net_dhcp/src/ip_client"]
mod ip_client {
    mod header;
    mod seq;
    pub mod set_config;
    mod wire;
}

use ip_client::set_config::{apply_lease, clear_lease, ApplyError};

const HEAD: [u8; 8] = [0x34, 0x50, 0x49, 0x4E, 1, 0, 3, 0];

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

fuzz_target!(|data: &[u8]| {
    let Some((&[pick, a, b, c, d, prefix, g0, g1, g2, g3], rest)) = data.split_first_chunk::<10>()
    else {
        return;
    };
    let mut reply = rest.to_vec();
    // Under bit 1 the magic, version and op are net.ip's for the call, and
    // under bit 2 a zero errno.
    if pick & 2 != 0 && reply.len() >= 8 {
        reply[..8].copy_from_slice(&HEAD);
    }
    if pick & 4 != 0 && reply.len() >= 10 {
        reply[8..10].copy_from_slice(&[0, 0]);
    }
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (seen, answer) = (asked.clone(), reply.clone());
    nonos_libc::set_responder(move |_, req| {
        seen.lock().unwrap().push(req.to_vec());
        answer.clone()
    });
    let (ip, gw) = ([a, b, c, d], [g0, g1, g2, g3]);
    let clear = pick & 1 != 0;
    let got = if clear { clear_lease(5) } else { apply_lease(5, ip, prefix, gw) };
    let asked = asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "one call");
    let q = &asked[0];
    let body = if clear { [0u8; 9] } else { [a, b, c, d, prefix, g0, g1, g2, g3] };
    assert!(q.len() == 29 && q[..8] == HEAD && word(q, 12) != 0, "the lease asked");
    assert!(word(q, 16) == 9 && q[20..] == body, "the address, prefix and gateway sent");
    let r = &reply[..reply.len().min(20)];
    if r.len() < 20 {
        return;
    }
    let want = match u16::from_le_bytes([r[8], r[9]]) {
        _ if r[..8] != HEAD => Err(ApplyError::BadResponse),
        0 => Ok(()),
        n => Err(ApplyError::Refused(n)),
    };
    assert_eq!(got, want, "a lease answered with {} bytes", r.len());
});
