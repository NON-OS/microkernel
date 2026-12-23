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
pub const OP_CONTROLLER_INFO: u16 = 0x0002;
pub const OP_IDENTIFY_CONTROLLER: u16 = 0x0003;
pub const OP_IDENTIFY_NAMESPACE: u16 = 0x0004;
pub const OP_SMART_HEALTH: u16 = 0x0005;
pub const OP_CAPACITY: u16 = 0x0006;
pub const OP_READ_BLOCKS: u16 = 0x0007;
pub const OP_WRITE_BLOCKS: u16 = 0x0008;
pub const OP_FLUSH: u16 = 0x0009;
/// Flush, the normal shutdown and the reset, before power goes; the
/// kernel alone (server::medium_rule).
pub const OP_POWER_OFF: u16 = 0x000A;
/// A read whose data goes to an IOVA the kernel lent this driver for the
/// call (docs/kernel/tide-direct-read.md), answered with a status alone; the
/// kernel alone (server::medium_rule).
pub const OP_READ_AT: u16 = 0x000B;
