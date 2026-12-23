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

//! Any bytes as a request to driver.nvme0, then as the body of a read or
//! write on a namespace of any size. The header is taken only with its magic
//! and version, its fields read from their offsets; the body gives exactly
//! what a plain model of the rule gives: at least one sector and at most the
//! most a command moves, ending inside the namespace with nothing wrapped.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvme_proofs::protocol::{decode_request, E_INVAL, E_MSGSIZE, E_NXIO, HDR_LEN, RW_HEADER_LEN};
use nvme_proofs::server::handlers::parse_rw_within;

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn model(body: &[u8], capacity: u64, max: u32) -> Result<(u64, u32), i32> {
    if body.len() < RW_HEADER_LEN {
        return Err(E_MSGSIZE);
    }
    let lba = u64::from(le32(body, 0)) | u64::from(le32(body, 4)) << 32;
    let n = le32(body, 8);
    if n == 0 || n > max {
        return Err(E_INVAL);
    }
    match u128::from(lba) + u128::from(n) {
        end if end > u128::from(u64::MAX) => Err(E_INVAL),
        end if end > u128::from(capacity) => Err(E_NXIO),
        _ => Ok((lba, n)),
    }
}

fuzz_target!(|data: &[u8]| {
    if let Some(req) = decode_request(data) {
        assert!(data.len() >= HDR_LEN && le32(data, 0) == 0x4e4e_564d);
        assert_eq!((req.request_id, req.payload_len), (le32(data, 12), le32(data, 16)));
    }
    let Some((head, body)) = data.split_first_chunk::<12>() else { return };
    let capacity = u64::from_le_bytes(head[..8].try_into().unwrap_or([0; 8]));
    let max = le32(head, 8) % 1024;
    assert_eq!(parse_rw_within(body, capacity, max), model(body, capacity, max));
});
