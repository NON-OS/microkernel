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

//! Any bytes as a UDP segment net.udp reads, from addresses the input names,
//! and the same bytes as a payload it builds and reads back. A segment read
//! hands out a payload inside it, of the length its header names less the
//! header; a datagram built reads back with its ports and payload unchanged.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_proofs::udp::{build, parse, BuildRequest, HDR_LEN};

fn addr(b: &[u8]) -> [u8; 4] {
    [b[0], b[1], b[2], b[3]]
}

fuzz_target!(|data: &[u8]| {
    if data.len() < 12 {
        return;
    }
    let (src, dst, seg) = (addr(&data[..4]), addr(&data[4..8]), &data[8..]);
    if let Ok((_, payload)) = parse(&src, &dst, seg) {
        let length = usize::from(u16::from_be_bytes([seg[4], seg[5]]));
        assert_eq!(payload.len(), length - HDR_LEN);
        assert_eq!(payload.as_ptr() as usize, seg.as_ptr() as usize + HDR_LEN);
    }
    let ports = (u16::from_be_bytes([data[8], data[9]]), u16::from_be_bytes([data[10], data[11]]));
    let req = BuildRequest { src, dst, src_port: ports.0, dst_port: ports.1, payload: &data[12..] };
    let mut out = vec![0u8; HDR_LEN + req.payload.len()];
    let Ok(n) = build(&req, &mut out) else { return };
    let Ok((h, payload)) = parse(&src, &dst, &out[..n]) else {
        panic!("a datagram built does not read back");
    };
    assert_eq!((h.src_port, h.dst_port), ports);
    assert_eq!(payload, req.payload);
});
