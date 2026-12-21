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

//! The status codes a request is answered with.

pub const E_OK: i32 = 0;
pub const E_AGAIN: i32 = -11;
pub const E_INVAL: i32 = -22;
/// The driver is up but this machine's audio is not one it can play
/// through; `OP_OUTPUT_STATUS` says why.
pub const E_NODEV: i32 = -19;
