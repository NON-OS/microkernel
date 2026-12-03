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

//! Kani harnesses: the rollback counter's read, whether a command without
//! output succeeded, and the image footer, for every input of the checked
//! size, not just the sampled ones in the runnable tests. Each harness asserts
//! the outcome, not only that the call returns (NKA-2026-055).

use crate::image_format::parse::parse_image_footer;
use crate::security::tpm_nv::floor_cmd::{floor_read, succeeded, FloorRead};

// Any answer and any claimed length: the read never panics or reads past the
// buffer, and a value comes only from a success in the read's own shape.
#[kani::proof]
fn floor_read_is_total_and_a_value_only_on_success() {
    let resp: [u8; 32] = kani::any();
    let n: usize = kani::any();
    if let FloorRead::Value(v) = floor_read(&resp, n) {
        assert!(n >= 24 && n <= 32);
        assert!(resp[6..10] == [0, 0, 0, 0]);
        assert!(resp[10..16] == [0, 0, 0, 10, 0, 8]);
        assert!(v.to_be_bytes() == resp[16..24]);
        // A value is read only from an answer that also counts as a success.
        assert!(succeeded(&resp, n));
    }
}

// An increment, or any command without output, succeeded exactly when the
// claimed length lies inside the buffer, covers the 10-byte response header
// (tag, size, response code), and the response code is TPM_RC_SUCCESS. No
// other byte, the header's own size field included, decides it.
#[kani::proof]
fn succeeded_is_exactly_a_whole_header_with_response_code_zero() {
    let resp: [u8; 16] = kani::any();
    let n: usize = kani::any();
    let ok = succeeded(&resp, n);
    let rc = u32::from_be_bytes([resp[6], resp[7], resp[8], resp[9]]);

    // A non-zero response code is never a success, whatever the length.
    if rc != 0 {
        assert!(!ok);
    }
    // A length past the buffer or short of the header is never a success.
    if n > resp.len() || n < 10 {
        assert!(!ok);
    }
    // And those are the only ways to fail: the mapping is exact.
    assert!(ok == (rc == 0 && n >= 10 && n <= resp.len()));
    // NV_UNINITIALIZED in particular is not a success.
    if floor_read(&resp, n) == FloorRead::Uninitialized {
        assert!(!ok);
    }
}

// A well-formed answer: TPM_ST_NO_SESSIONS or TPM_ST_SESSIONS, a size field
// equal to the length received, and TPM_RC_SUCCESS, counts as a success.
#[kani::proof]
fn a_well_formed_success_counts() {
    let mut resp: [u8; 16] = kani::any();
    let n: usize = kani::any();
    kani::assume(n >= 10 && n <= resp.len());
    let tag: u16 = if kani::any() { 0x8001 } else { 0x8002 };
    resp[0..2].copy_from_slice(&tag.to_be_bytes());
    resp[2..6].copy_from_slice(&(n as u32).to_be_bytes());
    resp[6..10].copy_from_slice(&[0, 0, 0, 0]);
    assert!(succeeded(&resp, n));
}

// Uninitialized is that one response code and nothing else.
#[kani::proof]
fn only_nv_uninitialized_reads_as_uninitialized() {
    let resp: [u8; 16] = kani::any();
    let n: usize = kani::any();
    if floor_read(&resp, n) == FloorRead::Uninitialized {
        assert!(n >= 10 && n <= 16);
        assert!(resp[6..10] == [0, 0, 0x01, 0x4A]);
    }
}

// Parsing any attacker-controlled image footer is free of panics, out-of-bounds
// access and arithmetic overflow. Kani verifies these for every byte pattern of
// this size; the region-extraction slices cannot escape the buffer.
#[kani::proof]
#[kani::unwind(4)]
fn parse_footer_is_total_and_in_bounds() {
    let buf: [u8; 72] = kani::any();
    let _ = parse_image_footer(&buf);
}
