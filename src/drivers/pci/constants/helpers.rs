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

use super::capabilities::*;
use super::registers::CFG_BAR0;

#[inline]
pub const fn bar_offset(index: u8) -> u16 {
    CFG_BAR0 + (index as u16 * 4)
}

pub fn capability_name(id: u8) -> &'static str {
    match id {
        CAP_ID_PM => "Power Management",
        CAP_ID_AGP => "AGP",
        CAP_ID_VPD => "Vital Product Data",
        CAP_ID_SLOT_ID => "Slot ID",
        CAP_ID_MSI => "MSI",
        CAP_ID_CHSWP => "CompactPCI Hot Swap",
        CAP_ID_PCIX => "PCI-X",
        CAP_ID_HT => "HyperTransport",
        CAP_ID_VNDR => "Vendor Specific",
        CAP_ID_DBG => "Debug Port",
        CAP_ID_CCRC => "CompactPCI CRC",
        CAP_ID_SHPC => "Hot Plug",
        CAP_ID_SSVID => "Subsystem Vendor ID",
        CAP_ID_AGP3 => "AGP 3.0",
        CAP_ID_SECDEV => "Secure Device",
        CAP_ID_PCIE => "PCI Express",
        CAP_ID_MSIX => "MSI-X",
        CAP_ID_SATA => "SATA",
        CAP_ID_AF => "Advanced Features",
        CAP_ID_EA => "Enhanced Allocation",
        CAP_ID_FPB => "Flattening Portal Bridge",
        _ => "Unknown",
    }
}
