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

//! The operations a client can ask of the driver.

pub const OP_HEALTHCHECK: u16 = 0x0001;
pub const OP_PROBE_CONFIG: u16 = 0x0002;
pub const OP_BUILD_INQUIRY: u16 = 0x0003;
pub const OP_BUILD_READ_CAPACITY10: u16 = 0x0004;
pub const OP_BUILD_READ10: u16 = 0x0005;
pub const OP_BUILD_WRITE10: u16 = 0x0006;
pub const OP_ACCEPT_CSW: u16 = 0x0007;
pub const OP_GET_STATE: u16 = 0x0008;
pub const OP_BUILD_TEST_UNIT_READY: u16 = 0x0009;
pub const OP_BUILD_REQUEST_SENSE: u16 = 0x000A;
pub const OP_DECODE_INQUIRY: u16 = 0x000B;
pub const OP_DECODE_CAPACITY: u16 = 0x000C;
pub const OP_DECODE_SENSE: u16 = 0x000D;
/// The block surface the kernel's USB mass-storage client uses: whole
/// 512-byte sectors of the one device this driver bound.
pub const OP_BLK_CAPACITY: u16 = 0x0020;
pub const OP_BLK_READ: u16 = 0x0021;
pub const OP_BLK_WRITE: u16 = 0x0022;
pub const OP_BLK_FLUSH: u16 = 0x0023;
