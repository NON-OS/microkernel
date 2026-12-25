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

//! AEAD open through the crypto capsule: `open` gates on `CAP_CRYPTO`,
//! bounds AAD and ciphertext sizes, round-trips the request, and checks the
//! plaintext length equals the ciphertext minus the tag.

use alloc::vec::Vec;

use super::{frame, status};
use crate::security::crypto_capsule::capability::gate_hash;
use crate::security::crypto_capsule::client::{seq::next_request_id, transport::round_trip};
use crate::security::crypto_capsule::error::CryptoCapsuleError;
use crate::security::crypto_capsule::protocol::{
    encode_request, AEAD_TAG_BYTES, MAX_AEAD_AAD_BYTES, MAX_AEAD_PT_BYTES,
};

pub(crate) fn open(
    op: u16,
    key: &[u8; 32],
    nonce: &[u8; 12],
    aad: &[u8],
    ciphertext: &[u8],
) -> Result<Vec<u8>, CryptoCapsuleError> {
    gate_hash()?;
    if aad.len() > MAX_AEAD_AAD_BYTES as usize {
        return Err(CryptoCapsuleError::OversizedRequest);
    }
    if ciphertext.len() < AEAD_TAG_BYTES as usize
        || ciphertext.len() > MAX_AEAD_PT_BYTES as usize + AEAD_TAG_BYTES as usize
    {
        return Err(CryptoCapsuleError::OversizedRequest);
    }
    let request_id = next_request_id();
    let mut body = frame::build(key, nonce, aad, ciphertext)?;
    let request = encode_request(op, 0, request_id, &body)?;
    // The body holds the key: it is wiped once the request is built from it.
    crate::crypto::secure_zero(&mut body);
    let mut resp = round_trip(request_id, request)?;
    let refused = match resp.status {
        0 if resp.body.len() + AEAD_TAG_BYTES as usize == ciphertext.len() => return Ok(resp.body),
        0 => CryptoCapsuleError::ProtocolMismatch,
        status => status::map(status),
    };
    // A reply refused, which may hold plaintext, is wiped before the refusal.
    crate::crypto::secure_zero(&mut resp.body);
    Err(refused)
}
