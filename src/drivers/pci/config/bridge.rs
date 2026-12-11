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

//! `BridgeConfigSpace`: type 1 header accessors for a PCI bridge:
//! primary, secondary and subordinate buses, I/O and memory base and
//! limit, memory window and bridge control.

use super::super::constants::*;
use super::super::error::Result;
use super::super::types::PciAddress;
use super::config_space::ConfigSpace;

pub struct BridgeConfigSpace {
    config: ConfigSpace,
}

impl BridgeConfigSpace {
    pub fn new(address: PciAddress) -> Self {
        Self { config: ConfigSpace::new(address) }
    }

    pub fn config(&self) -> &ConfigSpace {
        &self.config
    }

    pub fn primary_bus(&self) -> Result<u8> {
        self.config.read8(CFG_PRIMARY_BUS)
    }

    pub fn secondary_bus(&self) -> Result<u8> {
        self.config.read8(CFG_SECONDARY_BUS)
    }

    pub fn subordinate_bus(&self) -> Result<u8> {
        self.config.read8(CFG_SUBORDINATE_BUS)
    }

    pub fn io_base(&self) -> Result<u8> {
        self.config.read8(CFG_IO_BASE)
    }

    pub fn io_limit(&self) -> Result<u8> {
        self.config.read8(CFG_IO_LIMIT)
    }

    pub fn memory_base(&self) -> Result<u16> {
        self.config.read16(CFG_MEMORY_BASE)
    }

    pub fn memory_limit(&self) -> Result<u16> {
        self.config.read16(CFG_MEMORY_LIMIT)
    }

    pub fn bridge_control(&self) -> Result<u16> {
        self.config.read16(CFG_BRIDGE_CONTROL)
    }

    pub fn memory_window(&self) -> Result<(u32, u32)> {
        let base = (self.memory_base()? as u32 & 0xFFF0) << 16;
        let limit = ((self.memory_limit()? as u32 & 0xFFF0) << 16) | 0xFFFFF;
        Ok((base, limit))
    }
}
