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

//! The public key of a 32-byte Ed25519 secret seed.

use super::KeyPair;

/// The public key `secret` signs under: the encoding of [a]B, a the
/// clamped scalar of SHA-512(secret).
pub fn pubkey_from_secret(secret: &[u8; 32]) -> [u8; 32] {
    KeyPair::from_seed(*secret).public
}
