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

//! The crypto cryptoblock and BlockFS call: the shipping ChaCha20-Poly1305
//! and constant-time source by `#[path]`, BLAKE3 from its crate, and a nonce
//! source that never repeats in one process. A test needs every sealed
//! sector to open, not nonces nobody can guess.

#[path = "../../../src/crypto/symmetric/chacha20poly1305/mod.rs"]
pub mod chacha20poly1305;

#[path = "../../../src/crypto/util/constant_time/mod.rs"]
pub mod constant_time;

pub mod hash {
    pub fn blake3_hash(data: &[u8]) -> [u8; 32] {
        *blake3::hash(data).as_bytes()
    }
}

pub mod rng {
    use core::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(1);

    /// The kernel RNG can refuse; this one never does.
    #[derive(Debug)]
    pub struct NoEntropy;

    /// Fills `out` with a counter, so two sealed sectors never share a nonce.
    pub fn fill_random_bytes_secure(out: &mut [u8]) -> Result<(), NoEntropy> {
        let n = NEXT.fetch_add(1, Ordering::Relaxed).to_le_bytes();
        for (i, b) in out.iter_mut().enumerate() {
            *b = n[i % n.len()];
        }
        Ok(())
    }
}
