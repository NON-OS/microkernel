// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What an NV read or an NV command without output answered, for the floor
//! pair and the old one alike. Pure, so the host proofs hold the mapping to
//! each response code.

use super::consts::{response_code, RC_NV_UNINITIALIZED};

/// What a TPM2_NV_Read of the counter answered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorRead {
    Value(u64),
    /// Defined and never incremented, TPM_RC_NV_UNINITIALIZED: a counter just
    /// defined, on a new TPM or after one was deleted.
    Uninitialized,
    Unreadable,
}

/// The first `n` bytes of `resp`: on success, parameter size 10, then the
/// counter as a TPM2B of 8 bytes, then the password session's answer.
pub fn floor_read(resp: &[u8], n: usize) -> FloorRead {
    let Some(r) = resp.get(..n).filter(|r| r.len() >= 10) else {
        return FloorRead::Unreadable;
    };
    match response_code(r) {
        RC_NV_UNINITIALIZED => FloorRead::Uninitialized,
        0 if r.len() >= 24 && r[10..16] == [0, 0, 0, 10, 0, 8] => {
            let mut v = [0u8; 8];
            v.copy_from_slice(&r[16..24]);
            FloorRead::Value(u64::from_be_bytes(v))
        }
        _ => FloorRead::Unreadable,
    }
}

/// An increment, or any command without output, succeeded.
pub fn succeeded(resp: &[u8], n: usize) -> bool {
    resp.get(..n).is_some_and(|r| r.len() >= 10 && response_code(r) == 0)
}
