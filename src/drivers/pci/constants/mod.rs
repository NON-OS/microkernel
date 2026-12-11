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

//! PCI constants: config address packing, capability ids, class codes,
//! helpers, MSI, PCIe and register offsets, re-exported flat.

mod address_packing;
mod capabilities;
mod classes;
mod helpers;
mod msi;
mod pcie;
mod registers;

pub use address_packing::pci_config_address;
pub use capabilities::*;
pub use classes::*;
pub use helpers::*;
pub use msi::*;
pub use pcie::*;
pub use registers::*;
