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

//! Seal and open ChaCha20-Poly1305 records.

mod state;
mod tag;

pub use state::SealState;
use tag::{poly_key, tag};

use crate::chacha20;

pub const NONCE_LEN: usize = 12;
pub const TAG_LEN: usize = 16;

#[derive(Debug, PartialEq, Eq)]
pub enum SealError {
    /// The nonce space for this key is exhausted; the caller must rekey rather
    /// than ever repeat a nonce.
    NonceExhausted,
    /// The authentication tag did not verify: wrong key, tampered ciphertext,
    /// or wrong associated data.
    AuthFailed,
    /// The provided buffer was too short to hold ciphertext plus tag.
    ShortBuffer,
}

/// Seal `plaintext` into `out`, which must be `plaintext.len() + TAG_LEN`
/// bytes. Writes ciphertext followed by the 16-byte tag. The nonce must be
/// unique for `key`; prefer `SealState` to guarantee that.
pub fn seal(
    key: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    plaintext: &[u8],
    out: &mut [u8],
) -> Result<usize, SealError> {
    let total = plaintext.len() + TAG_LEN;
    if out.len() < total {
        return Err(SealError::ShortBuffer);
    }
    let ct = &mut out[..plaintext.len()];
    ct.copy_from_slice(plaintext);
    // Keystream starts at counter 1; counter 0 made the Poly1305 key.
    chacha20::apply_keystream(key, nonce, 1, ct);

    let otk = poly_key(key, nonce);
    let t = tag(&otk, aad, &out[..plaintext.len()]);
    out[plaintext.len()..total].copy_from_slice(&t);
    Ok(total)
}

/// Open a sealed buffer (ciphertext followed by tag) into `out`, which must be
/// at least `sealed.len() - TAG_LEN` bytes. Verifies the tag in constant time
/// first; on any mismatch nothing is written to `out` and AuthFailed is
/// returned, so a wrong key or tampered blob never yields plaintext.
pub fn open(
    key: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    sealed: &[u8],
    out: &mut [u8],
) -> Result<usize, SealError> {
    if sealed.len() < TAG_LEN {
        return Err(SealError::AuthFailed);
    }
    let ct_len = sealed.len() - TAG_LEN;
    if out.len() < ct_len {
        return Err(SealError::ShortBuffer);
    }
    let ciphertext = &sealed[..ct_len];
    let received = &sealed[ct_len..];

    let otk = poly_key(key, nonce);
    let expected = tag(&otk, aad, ciphertext);
    if !ct_eq(&expected, received) {
        return Err(SealError::AuthFailed);
    }

    out[..ct_len].copy_from_slice(ciphertext);
    chacha20::apply_keystream(key, nonce, 1, &mut out[..ct_len]);
    Ok(ct_len)
}

/// Constant-time 16-byte tag comparison: never short-circuits, so tag
/// verification does not leak how many bytes matched. Each byte difference
/// passes through `black_box`; without it the compiler turns the OR of the
/// differences into a compare that stops at the first differing byte.
fn ct_eq(a: &[u8; 16], b: &[u8]) -> bool {
    if b.len() != 16 {
        return false;
    }
    let mut diff = 0u8;
    for i in 0..16 {
        diff |= core::hint::black_box(a[i] ^ b[i]);
    }
    diff == 0
}
