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

//! NVMe wire opcodes: healthcheck, controller info, identify, SMART,
//! capacity, block read and write, flush, and the kernel-only
//! `OP_POWER_OFF` and lent-IOVA `OP_READ_AT`.

pub(in super::super) const OP_HEALTHCHECK: u16 = 0x0001;
pub(in super::super) const OP_CONTROLLER_INFO: u16 = 0x0002;
pub(in super::super) const OP_IDENTIFY_CONTROLLER: u16 = 0x0003;
pub(in super::super) const OP_IDENTIFY_NAMESPACE: u16 = 0x0004;
pub(in super::super) const OP_SMART_HEALTH: u16 = 0x0005;
pub(in super::super) const OP_CAPACITY: u16 = 0x0006;
pub(in super::super) const OP_READ_BLOCKS: u16 = 0x0007;
pub(in super::super) const OP_WRITE_BLOCKS: u16 = 0x0008;
/// Before power goes, the kernel alone (block_device::leave).
pub(in super::super) const OP_POWER_OFF: u16 = 0x000A;
pub(in super::super) const OP_FLUSH: u16 = 0x0009;
/// A read to an IOVA the kernel lent the domain of the capsule for the call
/// (docs/kernel/tide-direct-read.md); the kernel alone.
pub(in super::super) const OP_READ_AT: u16 = 0x000B;
