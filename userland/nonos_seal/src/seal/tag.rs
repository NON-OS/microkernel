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

//! Derive the one-time key and construct the authenticated data tag.

use super::NONCE_LEN;
use crate::chacha20;
use crate::poly1305::Poly1305;

/// Derive the Poly1305 one-time key: ChaCha20 block 0, first 32 bytes.
pub(super) fn poly_key(key: &[u8; 32], nonce: &[u8; NONCE_LEN]) -> [u8; 32] {
    let block = chacha20::block(key, nonce, 0);
    let mut out = [0u8; 32];
    out.copy_from_slice(&block[..32]);
    out
}

/// Compute the AEAD tag over associated data and ciphertext, per RFC 8439:
/// aad, zero pad to 16, ciphertext, zero pad to 16, then the two little-endian
/// 64-bit lengths.
pub(super) fn tag(otk: &[u8; 32], aad: &[u8], ciphertext: &[u8]) -> [u8; 16] {
    let mut mac = Poly1305::new(otk);
    mac.update(aad);
    pad16(&mut mac, aad.len());
    mac.update(ciphertext);
    pad16(&mut mac, ciphertext.len());
    let mut lengths = [0u8; 16];
    lengths[..8].copy_from_slice(&(aad.len() as u64).to_le_bytes());
    lengths[8..].copy_from_slice(&(ciphertext.len() as u64).to_le_bytes());
    mac.update(&lengths);
    mac.finalize()
}

fn pad16(mac: &mut Poly1305, len: usize) {
    let rem = len % 16;
    if rem != 0 {
        let zeros = [0u8; 16];
        mac.update(&zeros[..16 - rem]);
    }
}
