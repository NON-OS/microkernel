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
//! The fixed-output crypto calls into the arrays of the caller, returning
//! the call result as the raw wrappers do, so a call site moves by name.

use super::super::syscall::{
    call_raw, N_CRYPTO_HMAC_SHA256, N_CRYPTO_KECCAK256, N_CRYPTO_X25519_PUBLIC,
    N_CRYPTO_X25519_SHARED,
};

/// keccak256 of `data` into `out`: 32, or the errno.
pub fn keccak256_into(data: &[u8], out: &mut [u8; 32]) -> i64 {
    let args = [data.as_ptr() as u64, data.len() as u64, out.as_mut_ptr() as u64, 32, 0, 0];
    // SAFETY: `data` is read within its length; the kernel writes 32 bytes
    // into `out`, a 32-byte array borrowed mutably for the call.
    unsafe { call_raw(N_CRYPTO_KECCAK256, args) }
}

/// HMAC-SHA256 of `data` under `key` into `out`: the result of the call.
pub fn hmac_sha256_into(key: &[u8], data: &[u8], out: &mut [u8; 32]) -> i64 {
    let (k, d) = (key.as_ptr() as u64, data.as_ptr() as u64);
    let args = [k, key.len() as u64, d, data.len() as u64, out.as_mut_ptr() as u64, 0];
    // SAFETY: `key` and `data` are read within their lengths; the kernel
    // writes one 32-byte tag into `out`, borrowed mutably for the call.
    unsafe { call_raw(N_CRYPTO_HMAC_SHA256, args) }
}

/// The X25519 public key of `private` into `out`: the result of the call.
pub fn x25519_public_into(private: &[u8; 32], out: &mut [u8; 32]) -> i64 {
    let args = [private.as_ptr() as u64, out.as_mut_ptr() as u64, 0, 0, 0, 0];
    // SAFETY: the kernel reads 32 bytes of `private` and writes 32 into
    // `out`, both 32-byte arrays held for the call.
    unsafe { call_raw(N_CRYPTO_X25519_PUBLIC, args) }
}

/// The X25519 shared secret into `out`: the result of the call.
pub fn x25519_shared_into(private: &[u8; 32], public: &[u8; 32], out: &mut [u8; 32]) -> i64 {
    let args = [private.as_ptr() as u64, public.as_ptr() as u64, out.as_mut_ptr() as u64, 0, 0, 0];
    // SAFETY: the kernel reads 32 bytes of each key and writes 32 into `out`,
    // all 32-byte arrays held for the call.
    unsafe { call_raw(N_CRYPTO_X25519_SHARED, args) }
}
