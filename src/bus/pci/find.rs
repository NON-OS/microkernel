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

//! PCI device lookups over the scanned table: by vendor and device id,
//! by class and subclass with optional prog-if, counts, an extended
//! enumeration and `rescan`.

extern crate alloc;

use super::types::{devices, PciDevice, SCAN};

pub fn find_device_by_id(vendor: u16, device_id: u16) -> Option<PciDevice> {
    for &dev in devices() {
        if dev.vendor_id == vendor && dev.device_id == device_id {
            return Some(dev);
        }
    }
    None
}

pub fn find_device(class: u8, subclass: u8, prog_if: Option<u8>) -> Option<PciDevice> {
    for &dev in devices() {
        if dev.class == class && dev.subclass == subclass {
            if let Some(pi) = prog_if {
                if dev.prog_if == pi {
                    return Some(dev);
                }
            } else {
                return Some(dev);
            }
        }
    }
    None
}

pub fn find_devices(class: u8, subclass: u8) -> impl Iterator<Item = PciDevice> {
    devices().iter().filter_map(move |&dev| {
        if dev.class == class && dev.subclass == subclass {
            Some(dev)
        } else {
            None
        }
    })
}

pub fn device_count() -> usize {
    devices().len()
}

pub fn is_init() -> bool {
    SCAN.is_completed()
}

pub fn enumerate_devices() -> alloc::vec::Vec<PciDeviceExt> {
    extern crate alloc;
    devices()
        .iter()
        .filter_map(|dev| {
            if dev.is_valid() {
                Some(PciDeviceExt {
                    bus: dev.bus,
                    device: dev.device,
                    function: dev.function,
                    vendor_id: dev.vendor_id,
                    device_id: dev.device_id,
                    class: ((dev.class as u32) << 16)
                        | ((dev.subclass as u32) << 8)
                        | (dev.prog_if as u32),
                })
            } else {
                None
            }
        })
        .collect()
}

pub struct PciDeviceExt {
    pub bus: u8,
    pub device: u8,
    pub function: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class: u32,
}

pub fn rescan() {
    crate::bus::pci::init::init();
}

pub struct PciDriver {
    pub name: alloc::string::String,
}
