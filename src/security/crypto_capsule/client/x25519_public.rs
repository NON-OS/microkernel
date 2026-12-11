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

//! `x25519_public`: derives an X25519 public key from a 32-byte scalar
//! through the crypto capsule.

use super::super::error::CryptoCapsuleError;
use super::prf_op;

const OP_X25519_PUBLIC: u16 = 14;

pub fn x25519_public(private: &[u8; 32]) -> Result<[u8; 32], CryptoCapsuleError> {
    prf_op::fixed32(OP_X25519_PUBLIC, private)
}
