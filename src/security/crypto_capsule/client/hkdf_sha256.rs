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

//! `hkdf_sha256`: HKDF-SHA256 over a caller-built frame, computed by the
//! crypto capsule and returned at the requested output length.

use alloc::vec::Vec;

use super::super::error::CryptoCapsuleError;
use super::prf_op;

const OP_HKDF_SHA256: u16 = 17;

pub fn hkdf_sha256(frame: &[u8], out_len: usize) -> Result<Vec<u8>, CryptoCapsuleError> {
    prf_op::variable(OP_HKDF_SHA256, frame, out_len)
}
