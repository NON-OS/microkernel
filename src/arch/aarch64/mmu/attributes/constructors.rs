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

//! Preset `PageAttributes`: kernel code, data and read-only data, user code
//! and data, and Device-nGnRnE memory.

use super::kind::MemoryType;
use super::page::PageAttributes;

impl PageAttributes {
    pub const fn kernel_code() -> Self {
        Self::new(MemoryType::NormalWB, false, true, false, true, true, false)
    }

    pub const fn kernel_data() -> Self {
        Self::new(MemoryType::NormalWB, true, false, false, true, true, true)
    }

    pub const fn kernel_rodata() -> Self {
        Self::new(MemoryType::NormalWB, false, false, false, true, true, false)
    }

    pub const fn user_code() -> Self {
        Self::new(MemoryType::NormalWB, false, true, true, false, true, false)
    }

    pub const fn user_data() -> Self {
        Self::new(MemoryType::NormalWB, true, false, true, false, true, true)
    }

    pub const fn device() -> Self {
        Self::new(MemoryType::DeviceNGnRnE, true, false, false, true, true, true)
    }
}
