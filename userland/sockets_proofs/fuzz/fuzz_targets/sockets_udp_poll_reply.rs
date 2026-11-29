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

//! Any reply net.core could send to net.sockets' UDP POLL: the capsule's own
//! call and reply decode never panic, and accept exactly one well-formed
//! answer, the one byte of an OK reply to the POLL it asked, and nothing
//! else.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_libc::set_responder;
use sockets_proofs::clients::udp;

const NUDP: u32 = 0x4E55_4450;
const OP_POLL: u16 = 6;

fn le(b: &[u8]) -> u64 {
    b.iter().rev().fold(0, |n, &x| n << 8 | u64::from(x))
}

fuzz_target!(|data: &[u8]| {
    let reply = data.to_vec();
    set_responder(move |_endpoint, _req| reply.clone());
    let got = udp::poll(1, 5353);
    // The call's buffer holds the header and the one byte asked for; the
    // kernel cuts anything longer to it.
    let seen = &data[..data.len().min(21)];
    let well_formed = seen.len() >= 20
        && le(&seen[0..4]) == u64::from(NUDP)
        && le(&seen[6..8]) == u64::from(OP_POLL)
        && le(&seen[8..10]) == 0
        && le(&seen[16..20]) == 1
        && seen.len() == 21;
    match got {
        Ok(bits) => {
            assert!(well_formed, "accepted a reply that is not one OK byte");
            assert_eq!(bits, seen[20]);
        }
        Err(_) => assert!(!well_formed, "refused a well-formed reply"),
    }
});
