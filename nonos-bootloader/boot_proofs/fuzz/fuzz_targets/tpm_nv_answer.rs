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

//! The loader NV response parsers (tpm_nv/floor_cmd.rs) over any bytes and
//! any claimed length: an NV_Increment (or NV_Write, NV_WriteLock) succeeded
//! only for a whole header with response code 0; an NV_Read gives a value
//! only for code 0 with parameter size 10 and an 8-byte TPM2B, and
//! uninitialized only for TPM_RC_NV_UNINITIALIZED. Never a panic, never a
//! byte read past the length the transport gave.

#![no_main]

use boot_proofs::security::tpm_nv::consts::RC_NV_UNINITIALIZED;
use boot_proofs::security::tpm_nv::floor_cmd::{floor_read, succeeded, FloorRead};
use libfuzzer_sys::fuzz_target;

fn code(r: &[u8]) -> u32 {
    u32::from_be_bytes([r[6], r[7], r[8], r[9]])
}

fuzz_target!(|data: &[u8]| {
    let Some((&n, resp)) = data.split_first() else { return };
    // The length of the transport may be shorter or longer than the buffer.
    let n = usize::from(n);
    let seen = &resp[..n.min(resp.len())];
    let ok = succeeded(resp, n);
    assert_eq!(ok, n <= resp.len() && seen.len() >= 10 && code(seen) == 0);
    match floor_read(resp, n) {
        FloorRead::Value(v) => {
            assert!(n <= resp.len() && seen.len() >= 24 && code(seen) == 0);
            assert_eq!(&seen[10..16], &[0, 0, 0, 10, 0, 8]);
            assert_eq!(v.to_be_bytes(), seen[16..24]);
        }
        FloorRead::Uninitialized => {
            assert!(n <= resp.len() && seen.len() >= 10 && code(seen) == RC_NV_UNINITIALIZED);
        }
        FloorRead::Unreadable => {}
    }
});
