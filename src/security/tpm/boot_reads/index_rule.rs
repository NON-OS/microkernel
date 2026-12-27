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

//! The answer of a TPM that holds no index at the handle a command named.

/// Whether `rc` is `TPM_RC_HANDLE` naming a handle of the command, the code
/// a TPM gives when it holds no such index (TPM 2.0 Part 2, 6.6.3: a format
/// one code, bit 6 clear, the handle number in bits 8 to 10).
pub(crate) const fn names_no_index(rc: u32) -> bool {
    rc & 0x0FF == 0x08B && rc & 0x700 != 0 && rc & 0xFFFF_F800 == 0
}
