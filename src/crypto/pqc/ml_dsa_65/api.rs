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

//! The ML-DSA-65 API: `ml_dsa_65_verify` and `ml_dsa_65_verify_bytes`
//! through the dedicated verify stack, with length checks.

use super::constants::{PUBLICKEY_BYTES, SIGNATURE_BYTES};
use super::types::{MlDsa65Error, MlDsa65PublicKey, MlDsa65Signature};
use super::verify_stack;

pub fn ml_dsa_65_verify(pk: &MlDsa65PublicKey, msg: &[u8], sig: &MlDsa65Signature) -> bool {
    verify_stack::verify(&sig.bytes, msg, &pk.bytes) == 0
}

pub fn ml_dsa_65_verify_bytes(pk: &[u8], msg: &[u8], sig: &[u8]) -> Result<bool, MlDsa65Error> {
    if sig.len() != SIGNATURE_BYTES {
        return Err(MlDsa65Error::InvalidLength);
    }
    let pk: &[u8; PUBLICKEY_BYTES] = pk.try_into().map_err(|_| MlDsa65Error::InvalidLength)?;
    let rc = verify_stack::verify(sig, msg, pk);
    Ok(rc == 0)
}
