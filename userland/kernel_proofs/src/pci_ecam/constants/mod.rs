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

#[path = "../../../../../src/drivers/pci/constants/classes.rs"]
mod classes;
#[path = "../../../../../src/drivers/pci/constants/registers.rs"]
mod registers;

// Mounted once already, for the requester-id proofs.
pub use crate::proofs_2::pci_address::address_packing::pci_config_address;
pub use classes::*;
pub use registers::*;
