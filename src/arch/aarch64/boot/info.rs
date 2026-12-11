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

//! `BootInfo`: what the kernel knows of the machine at entry, from the device
//! tree or, without one, the QEMU virt defaults.

mod defaults;
mod limits;
mod memory;
mod methods;
mod types;
mod virt_ram;
mod virt_uart;

pub use crate::arch::fdt::reserved_set::Reserved;
pub use memory::{MemoryRegion, MemoryType};
pub use types::BootInfo;
