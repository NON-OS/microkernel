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

//! The Network page reads a lease only from a whole NDHC lease answer with
//! no error: an error answer of the same length is no lease.

use crate::wifi_lease::lease::NetStatus;
use crate::wifi_lease::lease_read::*;

fn answer(errno: u16, body_len: u32, state: u8) -> Vec<u8> {
    let mut r = vec![0u8; HDR_LEN + BODY_LEN];
    r[0..4].copy_from_slice(&MAGIC_NDHC.to_le_bytes());
    r[4..6].copy_from_slice(&VERSION.to_le_bytes());
    r[6..8].copy_from_slice(&OP_LEASE_STATUS.to_le_bytes());
    r[8..10].copy_from_slice(&errno.to_le_bytes());
    r[16..20].copy_from_slice(&body_len.to_le_bytes());
    r[HDR_LEN] = state;
    r[HDR_LEN + 1..HDR_LEN + 5].copy_from_slice(&[10, 0, 2, 15]);
    r
}

fn read(r: &[u8], got: i64) -> Option<NetStatus> {
    lease_body(r, got).map(decode)
}

#[test]
fn a_bound_lease_is_read() {
    let r = answer(0, BODY_LEN as u32, 3);
    assert!(
        matches!(read(&r, r.len() as i64), Some(NetStatus::Bound { lease, .. }) if lease.ip == [10, 0, 2, 15])
    );
}

#[test]
fn an_error_answer_of_full_length_is_no_lease() {
    let r = answer(5, BODY_LEN as u32, 3);
    assert!(read(&r, r.len() as i64).is_none());
}

#[test]
fn another_service_or_op_or_a_short_body_is_no_lease() {
    let full = answer(0, BODY_LEN as u32, 3);
    for at in [0usize, 4, 6] {
        let mut r = full.clone();
        r[at] ^= 0x40;
        assert!(read(&r, r.len() as i64).is_none(), "byte {at}");
    }
    let short = answer(0, 18, 3);
    assert!(read(&short, short.len() as i64).is_none(), "an 18-byte body");
    for got in [-1i64, 0, (HDR_LEN + BODY_LEN - 1) as i64] {
        assert!(read(&full, got).is_none(), "got {got}");
    }
    assert!(read(&full[..30], i64::MAX).is_none(), "a count past the buffer");
}
