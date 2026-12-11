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
//! What net.nym payload layer needs of its crypto: the AES of the capsule,
//! HKDF over BLAKE3, error type and wipe compiled in as they ship, and in
//! place of the calls of the kernel, x25519 from the reference crate and a
//! random source that counts, so each ephemeral key differs.

use core::sync::atomic::{AtomicU8, Ordering};

#[path = "../../capsule_net_nym/src/crypto/aes/mod.rs"]
pub mod aes;
#[path = "../../capsule_net_nym/src/crypto/hkdf_blake3/mod.rs"]
pub mod hkdf_blake3;
#[path = "../../capsule_net_nym/src/crypto/types.rs"]
pub mod types;
#[path = "../../capsule_net_nym/src/crypto/wipe.rs"]
pub mod wipe;

pub mod hash {
    use super::types::CryptoError;

    pub fn blake3(input: &[u8], out: &mut [u8; 32]) -> Result<(), CryptoError> {
        out.copy_from_slice(blake3::hash(input).as_bytes());
        Ok(())
    }
}

static NEXT: AtomicU8 = AtomicU8::new(1);

pub fn fill_random(out: &mut [u8]) -> Result<(), types::CryptoError> {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    for (i, b) in out.iter_mut().enumerate() {
        *b = n.wrapping_mul(31).wrapping_add(i as u8);
    }
    Ok(())
}

pub fn x25519_public(private: &[u8; 32], out: &mut [u8; 32]) -> Result<(), types::CryptoError> {
    let secret = x25519_dalek::StaticSecret::from(*private);
    out.copy_from_slice(x25519_dalek::PublicKey::from(&secret).as_bytes());
    Ok(())
}

pub fn x25519_shared(
    private: &[u8; 32],
    public: &[u8; 32],
    out: &mut [u8; 32],
) -> Result<(), types::CryptoError> {
    let secret = x25519_dalek::StaticSecret::from(*private);
    out.copy_from_slice(secret.diffie_hellman(&x25519_dalek::PublicKey::from(*public)).as_bytes());
    Ok(())
}
