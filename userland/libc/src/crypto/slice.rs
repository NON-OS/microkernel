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

//! The crypto calls over borrowed slices and arrays: what the raw-pointer
//! wrappers beside them do, with every buffer pointer and length taken
//! from the one borrow, so no caller can name memory it does not hold.
//! Capsules move to these before those wrappers become unsafe
//! (docs/security/holes.md, H-57).

use super::super::syscall::{
    call_raw, N_CRYPTO_HASH, N_CRYPTO_HKDF_SHA256, N_CRYPTO_HMAC_SHA256, N_CRYPTO_KECCAK256,
    N_CRYPTO_RANDOM, N_CRYPTO_X25519_PUBLIC, N_CRYPTO_X25519_SHARED,
};

fn ok32(rc: i64, out: [u8; 32]) -> Result<[u8; 32], i64> {
    if rc < 0 {
        Err(rc)
    } else {
        Ok(out)
    }
}

/// The digest of `data` under `algo`, as `crypto_hash`. The kernel writes
/// only when `out` is exactly the length of the digest, else EINVAL.
pub fn hash_into(algo: u64, data: &[u8], out: &mut [u8]) -> i64 {
    let args = [
        algo,
        data.as_ptr() as u64,
        data.len() as u64,
        out.as_mut_ptr() as u64,
        out.len() as u64,
        0,
    ];
    // SAFETY: `data` is read and `out` written by the kernel, each within the
    // length its own borrow gives, and both are held for the call.
    unsafe { call_raw(N_CRYPTO_HASH, args) }
}

/// Fill `buf` from the random source of the kernel, as `crypto_random`.
pub fn random_fill(buf: &mut [u8]) -> i64 {
    // SAFETY: the kernel writes `buf.len()` bytes at `buf`, which this call
    // borrows mutably for its whole length.
    unsafe { call_raw(N_CRYPTO_RANDOM, [buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0, 0]) }
}

/// keccak256 of `data`.
pub fn keccak256(data: &[u8]) -> Result<[u8; 32], i64> {
    let mut out = [0u8; 32];
    let args = [data.as_ptr() as u64, data.len() as u64, out.as_mut_ptr() as u64, 32, 0, 0];
    // SAFETY: `data` is borrowed for the call and read within its length; the
    // kernel writes 32 bytes into `out`, a local 32-byte array.
    ok32(unsafe { call_raw(N_CRYPTO_KECCAK256, args) }, out)
}

/// HMAC-SHA256 of `data` under `key`.
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> Result<[u8; 32], i64> {
    let mut out = [0u8; 32];
    let (k, d) = (key.as_ptr() as u64, data.as_ptr() as u64);
    let args = [k, key.len() as u64, d, data.len() as u64, out.as_mut_ptr() as u64, 0];
    // SAFETY: `key` and `data` are borrowed and read within their lengths; the
    // kernel writes one 32-byte tag into `out`, a local 32-byte array.
    ok32(unsafe { call_raw(N_CRYPTO_HMAC_SHA256, args) }, out)
}

/// HKDF-SHA256 over `frame`, filling all of `out`, as `crypto_hkdf_sha256`.
pub fn hkdf_sha256_into(frame: &[u8], out: &mut [u8]) -> i64 {
    let args = [
        frame.as_ptr() as u64,
        frame.len() as u64,
        out.as_mut_ptr() as u64,
        out.len() as u64,
        0,
        0,
    ];
    // SAFETY: the kernel reads `frame` within its length and writes exactly
    // `out.len()` bytes to `out`, both borrowed for the call.
    unsafe { call_raw(N_CRYPTO_HKDF_SHA256, args) }
}

/// The X25519 public key of `private`.
pub fn x25519_public(private: &[u8; 32]) -> Result<[u8; 32], i64> {
    let mut out = [0u8; 32];
    let args = [private.as_ptr() as u64, out.as_mut_ptr() as u64, 0, 0, 0, 0];
    // SAFETY: the kernel reads 32 bytes of `private` and writes 32 into `out`,
    // both 32-byte arrays held for the call.
    ok32(unsafe { call_raw(N_CRYPTO_X25519_PUBLIC, args) }, out)
}

/// The X25519 shared secret of `private` and `public`.
pub fn x25519_shared(private: &[u8; 32], public: &[u8; 32]) -> Result<[u8; 32], i64> {
    let mut out = [0u8; 32];
    let args = [private.as_ptr() as u64, public.as_ptr() as u64, out.as_mut_ptr() as u64, 0, 0, 0];
    // SAFETY: the kernel reads 32 bytes of each key and writes 32 into `out`,
    // all 32-byte arrays held for the call.
    ok32(unsafe { call_raw(N_CRYPTO_X25519_SHARED, args) }, out)
}
