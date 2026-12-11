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

//! `BusKind`: the bus a device record came from: PCI, ACPI, virtual, device
//! tree or firmware.

const BUS_KIND_PCI: u8 = 1;
const BUS_KIND_ACPI: u8 = 2;
const BUS_KIND_VIRT: u8 = 3;
// 4 is the device tree (C-13); 5 is what firmware hands over at boot.
const BUS_KIND_FDT: u8 = 4;
const BUS_KIND_FIRMWARE: u8 = 5;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BusKind {
    Pci = BUS_KIND_PCI,
    Acpi = BUS_KIND_ACPI,
    Virt = BUS_KIND_VIRT,
    /// Named by the device tree: no config space, see `broker::described`.
    Fdt = BUS_KIND_FDT,
    Firmware = BUS_KIND_FIRMWARE,
}
