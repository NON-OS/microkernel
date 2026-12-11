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

//! `is_dma_capable`: treats every PCI function as able to master DMA
//! except bridges and the base-peripheral class other than subclass 0x05.

use super::super::constants::*;
use super::super::types::PciDevice;

pub fn is_dma_capable(device: &PciDevice) -> bool {
    match device.class() {
        CLASS_BRIDGE => false,
        CLASS_BASE_PERIPHERAL => device.subclass() != 0x05,
        _ => true,
    }
}
