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
//! The developer key: Ed25519, its seed derived from the keyring machine
//! root under its own context, so it is the same key on every boot of this
//! machine and no other capsule or machine can derive it. Nothing keeps it:
//! it is derived for one op and its private half wiped after.

use nonos_ed25519::KeyPair;

pub const CONTEXT: &str = "NONOS keyring developer key v1";

pub fn keypair(root: &[u8; 32]) -> KeyPair {
    KeyPair::from_seed(blake3::derive_key(CONTEXT, root))
}

/// The id a person reads: BLAKE3-256 of the public key.
pub fn key_id(public: &[u8; 32]) -> [u8; 32] {
    *blake3::hash(public).as_bytes()
}
