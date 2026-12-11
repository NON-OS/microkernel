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

//! The PM4 opcodes init and submission use, as the PACKET3_* defines in
//! Linux amdgpu drivers/gpu/drm/amd/amdgpu/nvd.h give them.

pub const NOP: u8 = 0x10;
pub const SET_BASE: u8 = 0x11;
pub const CLEAR_STATE: u8 = 0x12;
pub const DISPATCH_DIRECT: u8 = 0x15;
pub const DISPATCH_INDIRECT: u8 = 0x16;
pub const CONTEXT_CONTROL: u8 = 0x28;
pub const WRITE_DATA: u8 = 0x37;
pub const WAIT_REG_MEM: u8 = 0x3C;
pub const INDIRECT_BUFFER: u8 = 0x3F;
pub const EVENT_WRITE: u8 = 0x46;
pub const RELEASE_MEM: u8 = 0x49;
pub const DMA_DATA: u8 = 0x50;
pub const ACQUIRE_MEM: u8 = 0x58;
pub const SET_CONTEXT_REG: u8 = 0x69;
pub const SET_SH_REG: u8 = 0x76;
pub const SET_UCONFIG_REG: u8 = 0x79;
pub const SET_RESOURCES: u8 = 0xA0;
pub const MAP_QUEUES: u8 = 0xA2;
pub const UNMAP_QUEUES: u8 = 0xA3;
