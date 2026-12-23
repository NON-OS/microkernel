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

use super::error::VerifyError;
use super::SIG_LEN;
use crate::crypto::keys::{
    constant_time_eq, derive_keyid, get_nonos_key, is_initialized, KeyId, KEYSTORE,
};
use core::convert::TryInto;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};

pub fn verify_signature_bytes(data: &[u8], sig_bytes: &[u8]) -> Result<KeyId, VerifyError> {
    if sig_bytes.len() != SIG_LEN {
        return Err(VerifyError::MalformedSignature);
    }
    if !is_initialized() {
        return Err(VerifyError::NotInitialized);
    }
    let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| VerifyError::MalformedSignature)?;
    let sig = Signature::from_bytes(&sig_arr);
    let store = KEYSTORE.lock();
    for pk_bytes in &store.keys[..store.count] {
        if let Ok(pk) = VerifyingKey::from_bytes(pk_bytes) {
            if pk.verify(data, &sig).is_ok() {
                if !constant_time_eq(pk_bytes, get_nonos_key()) {
                    return Err(VerifyError::KeyNotFound);
                }
                return Ok(derive_keyid(pk_bytes));
            }
        }
    }
    Err(VerifyError::InvalidSignature)
}
