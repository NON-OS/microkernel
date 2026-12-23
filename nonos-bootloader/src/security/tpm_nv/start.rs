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

//! The start approvals a release may sign: they name no PCR 4, so they hold on
//! every machine. The first increment of a counter never written, the first
//! write of a base never written, and the lock of one that was. While
//! the two indices stand, the TPM itself refuses a second increment or write,
//! and a second lock changes nothing, so another system that uses them first can
//! only begin a floor at 0 or above, and never lower, raise or restart one that
//! runs. Indices deleted under the empty owner password are another matter
//! (pair_read.rs). Pure.

extern crate alloc;
use alloc::vec::Vec;

use super::policy_digest::{
    sha256, TPM_CC_NV_INCREMENT, TPM_CC_NV_WRITE, TPM_CC_NV_WRITE_LOCK, TPM_CC_POLICY_COMMAND_CODE,
};
use super::wire::{frame, TPM_ST_NO_SESSIONS};

const TPM_CC_POLICY_NV_WRITTEN: u32 = 0x0000_018F;

/// Whether the index must be written already for a start with `cc`.
const fn needs_written(cc: u32) -> Option<bool> {
    match cc {
        TPM_CC_NV_INCREMENT | TPM_CC_NV_WRITE => Some(false),
        TPM_CC_NV_WRITE_LOCK => Some(true),
        _ => None,
    }
}

/// The policy a start approves for `cc` on an index `written` before or not:
/// PolicyCommandCode, then PolicyNvWritten, from an empty policy (Part 3,
/// 23.11 and 23.20). `None` when the command would not be the first.
pub fn start_policy(cc: u32, written: bool) -> Option<[u8; 32]> {
    if needs_written(cc) != Some(written) {
        return None;
    }
    let coded = sha256(&[&[0u8; 32], &TPM_CC_POLICY_COMMAND_CODE.to_be_bytes(), &cc.to_be_bytes()]);
    Some(sha256(&[&coded, &TPM_CC_POLICY_NV_WRITTEN.to_be_bytes(), &[written as u8]]))
}

/// PolicyNvWritten: the index is written, or it is not yet, when the session
/// authorizes a command on it.
pub fn policy_nv_written(session: u32, written: bool) -> Vec<u8> {
    let mut body = Vec::with_capacity(5);
    body.extend_from_slice(&session.to_be_bytes());
    body.push(written as u8);
    frame(TPM_ST_NO_SESSIONS, TPM_CC_POLICY_NV_WRITTEN, &body)
}
