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

//! `sub_bytes`: the computed S-box (`sub_byte`) applied to all 16 state bytes.

use super::sub_byte::sub_byte;
use super::types::BLOCK_BYTES;

pub(crate) fn sub_bytes(block: &mut [u8; BLOCK_BYTES]) {
    for byte in block.iter_mut() {
        *byte = sub_byte(*byte);
    }
}
