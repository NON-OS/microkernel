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

//! The crypto names the included circuit source expects, from the real sources.

#[path = "../../../capsule_net_anon/src/crypto/compare.rs"]
mod compare;
#[path = "../../../capsule_net_anon/src/crypto/wipe.rs"]
pub mod wipe;

pub use crate::keccak;
pub use crate::sha1;
pub use compare::equal;
#[path = "../../../capsule_net_anon/src/crypto/sha1_once.rs"]
mod sha1_once;
pub use crate::sha256::digest as sha256_software;
pub use nonos_aes::Ctr128Be;
pub use sha1_once::sha1_digest;

/// SHA-256 as the capsule asks the crypto pool for it, here from its own
/// software digest.
pub fn sha256(data: &[u8]) -> Result<[u8; 32], core::convert::Infallible> {
    Ok(crate::sha256::digest(data))
}

/// The Ed25519 check of crypto/digest.rs, from the same crate.
pub fn ed25519_verify(public: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> bool {
    nonos_ed25519::verify(public, message, &nonos_ed25519::Signature::from_bytes(signature))
}
