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

//! Whether this TPM implements a command: `TPM2_GetCapability` of
//! TPM_CAP_COMMANDS from that command's code. TPM 2.0 Part 2, 9.2
//! (TPMA_CC); Part 3, 30.2. SEAL refuses a TPM that lacks
//! TPM2_SetPrimaryPolicy, where the owner's policy path could not exist.

use crate::security::tpm::error::TpmError;
use crate::security::tpm::machine_key::consts::TPM_ST_NO_SESSIONS;
use crate::security::tpm::machine_key::run::run;
use crate::security::tpm::machine_key::wire::{checked, frame, u32_at};
use crate::security::tpm::machine_key::KeyError;

const TPM_CC_GET_CAPABILITY: u32 = 0x0000_017A;
const TPM_CAP_COMMANDS: u32 = 0x0000_0002;
/// TPMA_CC.commandIndex, and the vendor-specific bit.
const COMMAND_INDEX: u32 = 0xFFFF;
const VENDOR: u32 = 1 << 29;

/// Whether the TPM lists the TPM 2.0 command `cc`.
pub(super) fn implements(cc: u32) -> Result<bool, KeyError> {
    let mut body = [0u8; 12];
    body[0..4].copy_from_slice(&TPM_CAP_COMMANDS.to_be_bytes());
    body[4..8].copy_from_slice(&cc.to_be_bytes());
    body[8..12].copy_from_slice(&1u32.to_be_bytes());
    let resp = run(&frame(TPM_ST_NO_SESSIONS, TPM_CC_GET_CAPABILITY, &body))?;
    let r = checked(&resp)?;
    /* moreData, the capability, a count, then TPMA_CC from `cc` upward. */
    if u32_at(r, 11)? != TPM_CAP_COMMANDS {
        return Err(TpmError::InvalidResponse.into());
    }
    if u32_at(r, 15)? == 0 {
        return Ok(false);
    }
    let first = u32_at(r, 19)?;
    Ok(first & VENDOR == 0 && first & COMMAND_INDEX == cc & COMMAND_INDEX)
}
