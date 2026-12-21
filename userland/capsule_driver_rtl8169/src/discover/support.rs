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

//! Which device record is a part this driver takes: a Realtek PCI
//! Ethernet function whose device ID is in the table.

use nonos_libc::{DeviceRecord, BUS_KIND_PCI};

use crate::constants::pci::{REALTEK_VENDOR_ID, RTL8169_DEVICE_IDS};

const PCI_CLASS_NETWORK: u8 = 0x02;
const PCI_SUBCLASS_ETHERNET: u8 = 0x00;

pub fn is_supported(r: &DeviceRecord) -> bool {
    r.vendor == REALTEK_VENDOR_ID
        && r.bus_kind == BUS_KIND_PCI
        && RTL8169_DEVICE_IDS.contains(&r.device)
        && r.pci_class == PCI_CLASS_NETWORK
        && r.pci_subclass == PCI_SUBCLASS_ETHERNET
}
