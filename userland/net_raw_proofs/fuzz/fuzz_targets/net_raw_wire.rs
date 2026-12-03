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

//! A client's request: never a panic, never a body other than the one the
//! header says, and a reply to it always carries its op and id back.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_raw_proofs::protocol::{parse, reply, u32_at, HEADER, MAX_REPLY, MAX_REQUEST};

fuzz_target!(|data: &[u8]| {
    let Some(r) = parse(data) else { return };
    assert!(data.len() <= MAX_REQUEST);
    assert_eq!(r.body.len() + HEADER, data.len());
    assert_eq!(u32_at(data, 12), Some(r.body.len() as u32));
    let mut out = vec![0u8; MAX_REPLY];
    let body = &r.body[..r.body.len().min(MAX_REPLY - HEADER - 4)];
    let n = reply(&mut out, r.op, r.rid, -1, body).expect("fits");
    let back = &out[..n];
    assert_eq!(u32_at(back, 8), Some(r.rid));
    assert_eq!(&back[6..8], &r.op.to_le_bytes());
});
