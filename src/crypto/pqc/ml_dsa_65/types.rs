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

//! ML-DSA-65 types: `MlDsa65PublicKey`, `MlDsa65SecretKey` (whose
//! `Debug` hides the bytes), key pair, signature and `MlDsa65Error`.

use super::constants::{PUBLICKEY_BYTES, SECRETKEY_BYTES, SIGNATURE_BYTES};
use core::ptr;

#[repr(C)]
#[derive(Clone, Debug)]
pub struct MlDsa65PublicKey {
    pub bytes: [u8; PUBLICKEY_BYTES],
}

#[repr(C)]
#[derive(Clone)]
pub struct MlDsa65SecretKey {
    pub bytes: [u8; SECRETKEY_BYTES],
}

/// A logged or panicking `{:?}` names the key, never its bytes (NKA-2026-141).
impl core::fmt::Debug for MlDsa65SecretKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("MlDsa65SecretKey(redacted)")
    }
}

impl Drop for MlDsa65SecretKey {
    fn drop(&mut self) {
        for b in &mut self.bytes {
            // SAFETY: volatile write prevents compiler from optimizing out the zeroization
            unsafe { ptr::write_volatile(b, 0) };
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct MlDsa65Signature {
    pub bytes: [u8; SIGNATURE_BYTES],
}

#[repr(C)]
#[derive(Debug)]
pub struct MlDsa65KeyPair {
    pub public_key: MlDsa65PublicKey,
    pub secret_key: MlDsa65SecretKey,
}

#[derive(Debug)]
pub enum MlDsa65Error {
    FfiError,
    /// The call drew from a randomness source that failed; nothing it made
    /// is returned.
    RandomnessFailed,
    InvalidLength,
}
