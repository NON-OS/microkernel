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

//! Syscall-facing signatures: `sign_message` signs with an Ed25519 key
//! from the vault by id, `verify_signature_syscall` checks against a
//! vault public key, with `SyscallCryptoError` codes.

use crate::crypto::application::vault;
use crate::crypto::asymmetric::ed25519;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyscallCryptoError {
    KeyNotFound,
    PermissionDenied,
    InvalidArgument,
    BufferTooSmall,
    AlgorithmNotSupported,
    IoError,
}

pub fn sign_message(
    key_id: u32,
    message: &[u8],
    sig_buffer: &mut [u8],
) -> Result<usize, SyscallCryptoError> {
    if sig_buffer.len() < 64 {
        return Err(SyscallCryptoError::BufferTooSmall);
    }

    let private_key = match vault::get_signing_key(key_id) {
        Some(pk) => pk,
        None => return Err(SyscallCryptoError::KeyNotFound),
    };

    let keypair = ed25519::KeyPair::from_seed(private_key);
    let signature = ed25519::sign(&keypair, message);
    sig_buffer[..64].copy_from_slice(&signature.to_bytes());

    Ok(64)
}

pub fn verify_signature_syscall(
    key_id: u32,
    message: &[u8],
    signature: &[u8],
) -> Result<bool, SyscallCryptoError> {
    if signature.len() != 64 {
        return Err(SyscallCryptoError::InvalidArgument);
    }

    let public_key = match vault::get_public_key(key_id) {
        Some(pk) => pk,
        None => return Err(SyscallCryptoError::KeyNotFound),
    };

    let mut sig_array = [0u8; 64];
    sig_array.copy_from_slice(signature);
    let sig_struct = ed25519::Signature::from_bytes(&sig_array);

    Ok(ed25519::verify(&public_key, message, &sig_struct))
}
