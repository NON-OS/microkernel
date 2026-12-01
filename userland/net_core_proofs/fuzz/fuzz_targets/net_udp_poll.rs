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

//! Any frame a caller can send to net.core's UDP POLL: the header decode
//! and the body decode never panic, and the port they yield is the one an
//! independent reading of the same bytes gives.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_core_proofs::protocol::udp::E_BAD_LEN;
use net_core_proofs::server::parse_req::{parse, HDR_LEN};
use net_core_proofs::udp::poll_body::poll_port;

fn le(b: &[u8]) -> u64 {
    b.iter().rev().fold(0, |n, &x| n << 8 | u64::from(x))
}

fuzz_target!(|data: &[u8]| {
    // The body alone, as a handler that trusts no length would meet it.
    let want = match data.get(..2) {
        Some(p) => Ok(le(p) as u16),
        None => Err(E_BAD_LEN),
    };
    assert_eq!(poll_port(data), want);
    // And as the serve loop hands it on, behind a decoded header.
    if let Ok((_, body)) = parse(data) {
        assert!(data.len() >= HDR_LEN);
        let want = body.get(..2).map(|p| le(p) as u16).ok_or(E_BAD_LEN);
        assert_eq!(poll_port(body), want);
    }
});
