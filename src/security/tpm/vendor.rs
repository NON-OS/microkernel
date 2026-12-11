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

//! Who made the TPM, and its firmware: `TPM2_GetCapability` of eight TPM
//! properties from TPM_PT_MANUFACTURER, read only (TPM 2.0 Part 2, 6.13
//! and 6.14; Part 3, 30.2). The answer, in property order: the manufacturer
//! (four ASCII bytes, big-endian in its word), the four vendor-string
//! words, the TPM type of the vendor, and the two firmware-version words.

use super::machine_key::consts::TPM_ST_NO_SESSIONS;
use super::machine_key::run::run;
use super::machine_key::wire::{checked, frame};
use super::machine_key::KeyError;
use super::vendor_parse::{parse, TPM_CAP_TPM_PROPERTIES};
use crate::security::tpm::error::TpmError;

pub use super::vendor_parse::{COUNT, TPM_PT_MANUFACTURER};

const TPM_CC_GET_CAPABILITY: u32 = 0x0000_017A;

/// The eight values, or InvalidResponse when the TPM answered with other
/// properties, fewer of them, or out of order.
pub fn vendor() -> Result<[u32; COUNT], KeyError> {
    let mut body = [0u8; 12];
    body[0..4].copy_from_slice(&TPM_CAP_TPM_PROPERTIES.to_be_bytes());
    body[4..8].copy_from_slice(&TPM_PT_MANUFACTURER.to_be_bytes());
    body[8..12].copy_from_slice(&(COUNT as u32).to_be_bytes());
    let resp = run(&frame(TPM_ST_NO_SESSIONS, TPM_CC_GET_CAPABILITY, &body))?;
    parse(checked(&resp)?).ok_or_else(|| TpmError::InvalidResponse.into())
}
