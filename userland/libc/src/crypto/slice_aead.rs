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

//! The AEAD calls over borrowed slices. The kernel writes its output with
//! no length beside the pointer, so each call first checks that `out`
//! holds all the kernel will write, and refuses with EINVAL otherwise.

use super::super::syscall::{
    call_raw, N_CRYPTO_DECRYPT, N_CRYPTO_DECRYPT_AAD, N_CRYPTO_ENCRYPT, N_CRYPTO_ENCRYPT_AAD,
};

const EINVAL: i64 = -22;
/// The tag each AEAD appends.
pub const AEAD_TAG: usize = 16;
/// The most associated data a frame may carry, as the kernel holds it.
pub const AEAD_MAX_AAD: usize = 256;

/// The body of an AAD frame (`u32` LE length, that many bytes of associated
/// data, then the body), as the kernel splits it; `None` when it would refuse.
pub fn aad_frame_body(frame: &[u8]) -> Option<usize> {
    let n = u32::from_le_bytes(frame.get(..4)?.try_into().ok()?) as usize;
    if n > AEAD_MAX_AAD || 4 + n > frame.len() {
        return None;
    }
    Some(frame.len() - 4 - n)
}

fn call(
    num: i64,
    algo: u64,
    key: &[u8; 32],
    nonce: &[u8; 12],
    input: &[u8],
    out: &mut [u8],
) -> i64 {
    let (k, n, i) = (key.as_ptr() as u64, nonce.as_ptr() as u64, input.as_ptr() as u64);
    // SAFETY: the kernel reads 32 bytes of `key`, 12 of `nonce` and `input`
    // within its length; every caller here has checked that `out` holds all
    // it writes. Each buffer is borrowed for the call.
    unsafe { call_raw(num, [algo, k, n, i, input.len() as u64, out.as_mut_ptr() as u64]) }
}

/// Seal `plaintext` into `out`, which must hold its length plus the tag.
pub fn encrypt_into(
    algo: u64,
    key: &[u8; 32],
    nonce: &[u8; 12],
    plaintext: &[u8],
    out: &mut [u8],
) -> i64 {
    if out.len() < plaintext.len().saturating_add(AEAD_TAG) {
        return EINVAL;
    }
    call(N_CRYPTO_ENCRYPT, algo, key, nonce, plaintext, out)
}

/// Open `ciphertext` into `out`, which must hold it less the tag.
pub fn decrypt_into(
    algo: u64,
    key: &[u8; 32],
    nonce: &[u8; 12],
    ciphertext: &[u8],
    out: &mut [u8],
) -> i64 {
    if ciphertext.len() < AEAD_TAG || out.len() < ciphertext.len() - AEAD_TAG {
        return EINVAL;
    }
    call(N_CRYPTO_DECRYPT, algo, key, nonce, ciphertext, out)
}

/// Seal the body of the AAD `frame` into `out`, which must hold the body
/// plus the tag.
pub fn encrypt_aad_into(
    algo: u64,
    key: &[u8; 32],
    nonce: &[u8; 12],
    frame: &[u8],
    out: &mut [u8],
) -> i64 {
    match aad_frame_body(frame) {
        Some(body) if out.len() >= body + AEAD_TAG => {
            call(N_CRYPTO_ENCRYPT_AAD, algo, key, nonce, frame, out)
        }
        _ => EINVAL,
    }
}

/// Open the ciphertext body of the AAD `frame` into `out`, which must hold
/// it less the tag.
pub fn decrypt_aad_into(
    algo: u64,
    key: &[u8; 32],
    nonce: &[u8; 12],
    frame: &[u8],
    out: &mut [u8],
) -> i64 {
    match aad_frame_body(frame) {
        Some(body) if body >= AEAD_TAG && out.len() >= body - AEAD_TAG => {
            call(N_CRYPTO_DECRYPT_AAD, algo, key, nonce, frame, out)
        }
        _ => EINVAL,
    }
}
