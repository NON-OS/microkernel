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

//! `TPM2_GetCapability` of TPM_PT_PERMANENT: whether the owner and lockout
//! authorisations are set. TPM 2.0 Part 2, 8.6 (TPMA_PERMANENT); Part 3,
//! 30.2.

use crate::security::tpm::error::TpmError;
use crate::security::tpm::machine_key::consts::TPM_ST_NO_SESSIONS;
use crate::security::tpm::machine_key::run::run;
use crate::security::tpm::machine_key::wire::{checked, frame, u32_at};
use crate::security::tpm::machine_key::KeyError;

const TPM_CC_GET_CAPABILITY: u32 = 0x0000_017A;
const TPM_CAP_TPM_PROPERTIES: u32 = 0x0000_0006;
const TPM_PT_PERMANENT: u32 = 0x0000_0200;

/// TPMA_PERMANENT.ownerAuthSet: TPM2_HierarchyChangeAuth set the owner's.
pub(super) const OWNER_AUTH_SET: u32 = 1 << 0;
/// TPMA_PERMANENT.lockoutAuthSet: the same for the lockout hierarchy.
pub(super) const LOCKOUT_AUTH_SET: u32 = 1 << 2;

/// TPMA_PERMANENT as the TPM reports it now.
pub(in crate::security::tpm) fn permanent() -> Result<u32, KeyError> {
    let mut body = [0u8; 12];
    body[0..4].copy_from_slice(&TPM_CAP_TPM_PROPERTIES.to_be_bytes());
    body[4..8].copy_from_slice(&TPM_PT_PERMANENT.to_be_bytes());
    body[8..12].copy_from_slice(&1u32.to_be_bytes());
    let resp = run(&frame(TPM_ST_NO_SESSIONS, TPM_CC_GET_CAPABILITY, &body))?;
    let r = checked(&resp)?;
    /* moreData, then TPMS_CAPABILITY_DATA: the capability, a count, and
     * (property, value) pairs from the one asked for. */
    if u32_at(r, 11)? != TPM_CAP_TPM_PROPERTIES || u32_at(r, 15)? == 0 || u32_at(r, 19)? != TPM_PT_PERMANENT {
        return Err(TpmError::InvalidResponse.into());
    }
    u32_at(r, 23)
}

/// Whether the owner authorisation is set.
pub(in crate::security::tpm) fn owner_auth_set() -> Result<bool, KeyError> {
    Ok(permanent()? & OWNER_AUTH_SET != 0)
}
