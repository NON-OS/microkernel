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

//! What the session table needs of net.nym's crypto: the session key type,
//! as `crypto/types.rs` defines it, and a random source. The table never
//! reads the bytes it draws; a counter that never repeats stands in for the
//! kernel's source, so two draws are never the same bytes.

/// A session key, `crypto/types.rs`'s `Key`.
pub type Key = [u8; 32];

pub mod random {
    use super::types::CryptoError;

    use core::sync::atomic::{AtomicU64, Ordering};

    static DRAWS: AtomicU64 = AtomicU64::new(1);

    /// Fill `out`; the kernel's source on the device, a splitmix64 stream
    /// over a counter of draws here.
    pub fn fill_random(out: &mut [u8]) -> Result<(), CryptoError> {
        let mut x = DRAWS.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for chunk in out.chunks_mut(8) {
            x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            chunk.copy_from_slice(&z.to_le_bytes()[..chunk.len()]);
        }
        Ok(())
    }
}

/// net.nym's own volatile wipe, the one its secrets are cleared with.
#[path = "../../capsule_net_nym/src/crypto/wipe.rs"]
pub mod wipe;

/// net.nym's `CryptoError` and key types, as the capsule defines them.
#[path = "../../capsule_net_nym/src/crypto/types.rs"]
pub mod types;

/// BLAKE3, which the capsule asks the kernel for, from the reference crate.
pub mod hash {
    use super::types::CryptoError;

    pub fn blake3(input: &[u8], out: &mut [u8; 32]) -> Result<(), CryptoError> {
        out.copy_from_slice(blake3::hash(input).as_bytes());
        Ok(())
    }
}

/// HKDF over BLAKE3, the capsule's own, which the gateway key is derived with.
#[path = "../../capsule_net_nym/src/crypto/hkdf_blake3/mod.rs"]
pub mod hkdf_blake3;

pub mod ed25519 {
    /// The identity's public half. The wipe proofs never read it, so it is
    /// the seed's first bytes rather than a curve point.
    pub fn pubkey(seed: &[u8; 32], out: &mut [u8; 32]) -> usize {
        out.copy_from_slice(seed);
        32
    }
}

/// The ciphers and hashes net.nym runs in-capsule, as they ship: ChaCha20,
/// keyed BLAKE2b and the LIONESS built on them, and AES with POLYVAL under
/// AES-GCM-SIV, the gateway's AEAD, with the RFC 8452 vectors POLYVAL carries.
#[path = "../../capsule_net_nym/src/crypto/aes/mod.rs"]
pub mod aes;
#[path = "../../capsule_net_nym/src/crypto/blake2b/mod.rs"]
pub mod blake2b;
#[path = "../../capsule_net_nym/src/crypto/chacha20/mod.rs"]
pub mod chacha20;
#[path = "../../capsule_net_nym/src/crypto/gcm_siv/mod.rs"]
pub mod gcm_siv;
#[path = "../../capsule_net_nym/src/crypto/lioness/mod.rs"]
pub mod lioness;
#[path = "../../capsule_net_nym/src/crypto/polyval/mod.rs"]
pub mod polyval;

/// X25519, which the capsule asks the kernel for, from the reference crate.
pub mod ecdh;

/// HKDF and HMAC over SHA-256, which the capsule asks the kernel for, from
/// the reference crates.
pub mod kdf;
