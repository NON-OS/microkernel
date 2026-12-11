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

//! Chipset config reads and writes for SMM detection, through the kernel
//! PCI config transport, which serialises the shared index and data ports.
//! An offset past the legacy 256 bytes reads as all-ones and is not written.

use crate::drivers::pci::config::{read32_unchecked, write32_unchecked};

pub fn read_pci_dword(bus: u8, device: u8, function: u8, offset: u16) -> u32 {
    match u8::try_from(offset) {
        Ok(o) => read32_unchecked(bus, device, function, o),
        Err(_) => !0,
    }
}

pub fn read_pci_byte(bus: u8, device: u8, function: u8, offset: u16) -> u8 {
    (read_pci_dword(bus, device, function, offset) >> ((offset & 3) * 8)) as u8
}

pub fn write_pci_byte(bus: u8, device: u8, function: u8, offset: u16, value: u8) {
    let Ok(o) = u8::try_from(offset) else {
        return;
    };
    let shift = (offset & 3) * 8;
    let data = read32_unchecked(bus, device, function, o) & !(0xFF << shift);
    write32_unchecked(bus, device, function, o, data | ((value as u32) << shift));
}

pub fn get_acpi_pm_base() -> Option<u16> {
    let base = (read_pci_dword(0, 31, 0, 0x40) & 0xFF80) as u16;
    if base != 0 {
        Some(base)
    } else {
        None
    }
}
