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

//! net.dns wire constants: magic NDNS, OP_RESOLVE_A and its error codes,
//! including E_NO_LEASE and E_NOT_DIRECT.

pub const MAGIC_NDNS: u32 = 0x4E44_4E53;

pub const OP_RESOLVE_A: u16 = 2;

pub const E_OK: u16 = 0;
pub const E_BAD_OP: u16 = 3;
/// No DNS server answered in time: the code net.dns used before net.core
/// took its name, which the browser and net.sockets still read as a network
/// with no working resolver rather than a name that does not exist.
pub const E_TIMEOUT: u16 = 6;
pub const E_NAME_INVALID: u16 = 9;
pub const E_SERVFAIL: u16 = 10;
pub const E_NO_LEASE: u16 = 11;
/// The chosen network is not Direct: the name would go out in the clear.
pub const E_NOT_DIRECT: u16 = 12;
