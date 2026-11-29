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

//! The two hierarchy commands SEAL sends, each authorised by the hierarchy's
//! present authValue, the empty password: `TPM2_SetPrimaryPolicy` (Part 3,
//! 24.8) and `TPM2_HierarchyChangeAuth` (Part 3, 24.10). The new authValue
//! is in the command in the clear, as TPM 2.0 allows with an unsalted
//! session; a party on the TPM's bus during SEAL sees it. The command is
//! wiped once sent.

use alloc::vec::Vec;

use crate::security::hardening::memory_sanitization::secure_zero_slice;
use crate::security::tpm::machine_key::consts::TPM_ST_SESSIONS;
use crate::security::tpm::machine_key::run::run;
use crate::security::tpm::machine_key::wire::{checked, frame};
use crate::security::tpm::machine_key::KeyError;

pub(super) const TPM_RH_OWNER: u32 = 0x4000_0001;
pub(super) const TPM_RH_LOCKOUT: u32 = 0x4000_000A;
pub(super) const TPM_CC_SET_PRIMARY_POLICY: u32 = 0x0000_012E;
const TPM_CC_HIERARCHY_CHANGE_AUTH: u32 = 0x0000_0129;
const TPM_RS_PW: u32 = 0x4000_0009;
const TPM_ALG_SHA256: u16 = 0x000B;

/// The handle, then one password session presenting the empty authValue.
fn authorised(handle: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(64);
    body.extend_from_slice(&handle.to_be_bytes());
    body.extend_from_slice(&9u32.to_be_bytes());
    body.extend_from_slice(&TPM_RS_PW.to_be_bytes());
    body.extend_from_slice(&[0, 0, 0, 0, 0]);
    body
}

pub(super) fn build_set_primary_policy(hierarchy: u32, policy: &[u8; 32]) -> Vec<u8> {
    let mut body = authorised(hierarchy);
    body.extend_from_slice(&32u16.to_be_bytes());
    body.extend_from_slice(policy);
    body.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    frame(TPM_ST_SESSIONS, TPM_CC_SET_PRIMARY_POLICY, &body)
}

pub(super) fn build_change_auth(hierarchy: u32, new_auth: &[u8; 32]) -> Vec<u8> {
    let mut body = authorised(hierarchy);
    body.extend_from_slice(&32u16.to_be_bytes());
    body.extend_from_slice(new_auth);
    let cmd = frame(TPM_ST_SESSIONS, TPM_CC_HIERARCHY_CHANGE_AUTH, &body);
    secure_zero_slice(&mut body);
    cmd
}

/// Send `cmd`, wipe it, and report the TPM's verdict.
pub(super) fn send(mut cmd: Vec<u8>) -> Result<(), KeyError> {
    let answer = run(&cmd);
    secure_zero_slice(&mut cmd);
    checked(&answer?).map(|_| ())
}
