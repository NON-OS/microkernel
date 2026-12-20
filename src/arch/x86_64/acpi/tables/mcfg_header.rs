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

//! The PCI `header_type` mask and standard type, and the `capability_ids`
//! used when walking a capability list.

pub mod header_type {
    pub const TYPE_MASK: u8 = 0x7F;
    pub const STANDARD: u8 = 0x00;
}

pub mod capability_ids {
    pub const PM: u8 = 0x01;
    pub const AGP: u8 = 0x02;
    pub const VPD: u8 = 0x03;
    pub const MSI: u8 = 0x05;
    pub const PCIE: u8 = 0x10;
    pub const SATA: u8 = 0x12;
    pub const AF: u8 = 0x13;
}
