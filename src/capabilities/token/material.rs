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

//! `token_material`: lays the holder module of a capability token, rights bits,
//! expiry, nonce and authority fields into 128 bytes, and `mac64` makes
//! the two keyed BLAKE3 halves of its 64-byte tag. `expiry_has_word`
//! says whether the expiry of a token is written apart from no expiry.

use crate::crypto::Blake3Hasher;

use super::types::CapabilityToken;

// 8+8+8+8 legacy (owner/bits/exp/nonce) +
// 8+4+4+32+16+8+1 new authority material = 105 bytes, padded to 128.
pub(super) const TOKEN_MATERIAL_SIZE: usize = 128;

/// True when the material writes the expiry of `tok` apart from no expiry.
/// No expiry is written as 0, so a token that expires at 0 would share its
/// tag with the same token without expiry: such a token is never signed
/// and never verifies (NKA-2026-141).
pub(super) fn expiry_has_word(tok: &CapabilityToken) -> bool {
    tok.expires_at_ms != Some(0)
}

/// The 128-byte material a token tag covers; `bits` is the rights word.
/// Callers ask `expiry_has_word` first.
pub fn token_material(tok: &CapabilityToken, bits: u64) -> [u8; TOKEN_MATERIAL_SIZE] {
    let mut out = [0u8; TOKEN_MATERIAL_SIZE];
    out[0..8].copy_from_slice(&tok.owner_module.to_le_bytes());
    out[8..16].copy_from_slice(&bits.to_le_bytes());
    out[16..24].copy_from_slice(&tok.expires_at_ms.unwrap_or(0).to_le_bytes());
    out[24..32].copy_from_slice(&tok.nonce.to_le_bytes());
    out[32..40].copy_from_slice(&tok.token_id.to_le_bytes());
    out[40..44].copy_from_slice(&tok.subject_capsule_id.to_le_bytes());
    out[44..48].copy_from_slice(&tok.subject_asid.to_le_bytes());
    out[48..80].copy_from_slice(&tok.subject_measurement);
    out[80..96].copy_from_slice(&tok.boot_session_nonce);
    out[96..104].copy_from_slice(&tok.revocation_epoch.to_le_bytes());
    out[104] = tok.delegation_depth;
    out
}

/// The 64 byte tag of the token: one keyed BLAKE3 over the material, read to 64
/// bytes of extended output. Two compressions over the 128 byte material;
/// its first 32 bytes are `blake3_keyed_hash(key, mat)`.
pub fn mac64(key: &[u8; 32], mat: &[u8]) -> [u8; 64] {
    let mut h = Blake3Hasher::new_keyed(key);
    h.update(mat);
    let mut out = [0u8; 64];
    h.finalize_xof().fill(&mut out);
    out
}
