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

//! `hash_sha3_256`: a 32-byte SHA3-256 digest computed by the crypto capsule
//! through the fixed-size hash request path.

use super::super::error::CryptoCapsuleError;
use super::super::protocol::OP_SHA3_256_HASH;
use super::hash_op::fixed_size_hash;

pub fn hash_sha3_256(input: &[u8]) -> Result<[u8; 32], CryptoCapsuleError> {
    fixed_size_hash::<32>(OP_SHA3_256_HASH, input)
}
