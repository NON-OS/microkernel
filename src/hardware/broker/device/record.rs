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

//! `DeviceRecord`: the `#[repr(C)]` broker ABI record of the bus of a device,
//! class codes, ids, flags, IRQ routing, NUMA node and six bars, with
//! `empty` and `NUMA_UNKNOWN`.

use super::bar::Bar;

/// `numa_node` for a device no firmware table places.
pub const NUMA_UNKNOWN: u8 = 0xFF;

crate::plain_struct! {
    #[repr(C)]
    #[derive(Debug, Clone, Copy)]
    pub struct DeviceRecord {
        pub device_id: u64,
        pub bus_kind: u8,
        pub pci_class: u8,
        pub pci_subclass: u8,
        pub pci_progif: u8,
        pub class: u32,
        pub vendor: u16,
        pub device: u16,
        pub flags: u32,
        pub bar_count: u8,
        pub irq_line: u8,
        pub irq_pin: u8,
        /// Proximity domain, 0xFF when unknown or past 254 (`acpi::numa_node`).
        pub numa_node: u8,
        pub irq_source: u32,
        pub bars: [Bar; 6],
    }
}

impl DeviceRecord {
    pub const fn empty() -> Self {
        Self {
            device_id: 0,
            bus_kind: 0,
            pci_class: 0,
            pci_subclass: 0,
            pci_progif: 0,
            class: 0,
            vendor: 0,
            device: 0,
            flags: 0,
            bar_count: 0,
            irq_line: 0xFF,
            irq_pin: 0,
            numa_node: NUMA_UNKNOWN,
            irq_source: 0,
            bars: [Bar::empty(); 6],
        }
    }
}

const _: () = assert!(core::mem::size_of::<DeviceRecord>() == 176);
