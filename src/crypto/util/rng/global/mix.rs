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

//! The key the ChaCha generator of the kernel is seeded or reseeded with: every
//! input, the loader seed and the entropy of the kernel among them, through
//! one BLAKE3 key derivation. An XOR of the inputs is as strong as its best
//! input only while the inputs are independent; the derivation needs no such
//! assumption, so a loader seed that tracks the kernel jitter, or the
//! reverse, cannot cancel either. Pure, so it is held on the host
//! (crypto_proofs).

use crate::crypto::hash::blake3::Hasher;

/// The derive_key context of BLAKE3, so the key is this mix and no other
//those of / derivation.
pub(crate) const CONTEXT: &str = "NONOS 2026-12 kernel rng seed mix";

/// The most inputs one mix takes.
pub(crate) const MAX_INPUTS: usize = 16;

/// The 32-byte key from `inputs`, in order. Each is preceded by its length,
/// so no two different lists of inputs give the same stream to hash. More
/// than MAX_INPUTS is the error of a caller: the extra inputs are not taken.
pub(crate) fn mix(inputs: &[&[u8]]) -> [u8; 32] {
    let mut h = Hasher::new_derive_key(CONTEXT);
    h.update(&(inputs.len().min(MAX_INPUTS) as u64).to_le_bytes());
    for input in inputs.iter().take(MAX_INPUTS) {
        h.update(&(input.len() as u64).to_le_bytes());
        h.update(input);
    }
    // The hasher wipes its own state when dropped (hasher.rs).
    h.finalize()
}
