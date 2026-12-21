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

//! Any bytes as a block wire request and as the names a disk gives: the
//! header a driver reads is the one it answers under, and an IDENTIFY body
//! holds only what fits and prints.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_blk_wire::*;

const MAGIC: [u8; 4] = 0x4e42_5731u32.to_le_bytes();

fn header_again(b: &[u8]) {
    let req = decode_request(b);
    assert_eq!(req.is_some(), b.len() >= HDR_LEN && b[..4] == MAGIC && b[4..6] == [1, 0]);
    let Some(req) = req else { return };
    let mut out = [0u8; RESP_HDR_LEN];
    encode_response_header(&mut out, &req, req.payload_len);
    assert_eq!(out, b[..HDR_LEN]);
    let body = b.len() - HDR_LEN;
    if body_fits(&req, body) {
        assert_eq!(body, req.payload_len as usize);
        assert!(req.op == OP_WRITE || body <= RW_HEADER_LEN);
    }
}

fn trimmed(f: &[u8]) -> &[u8] {
    &f[..f.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1)]
}

fn identify(b: &[u8]) {
    let (Some(&cut), Some(&medium)) = (b.first(), b.get(1)) else { return };
    let rest = &b[2..];
    let (model, serial) = rest.split_at((cut as usize).min(rest.len()));
    let prints = |f: &[u8]| f.iter().all(|c| (0x20..=0x7e).contains(c));
    let (m, s) = (trimmed(model), trimmed(serial));
    let fits = m.len() <= 40 && s.len() <= 20 && prints(m) && prints(s);
    let Some(out) = encode_identify(model, serial, medium) else { return assert!(!fits) };
    assert!(fits);
    assert_eq!((out[0] as usize, out[1] as usize, out[2], out[3]), (m.len(), s.len(), medium, 0));
    assert_eq!(&out[4..4 + m.len()], m);
    assert_eq!(&out[44..44 + s.len()], s);
    assert!(out[4 + m.len()..44].iter().chain(&out[44 + s.len()..]).all(|&c| c == 0));
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, b)) = data.split_first() else { return };
    if pick & 1 == 0 {
        header_again(b);
    } else {
        identify(b);
    }
});
