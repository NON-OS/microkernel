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

//! The report line of a device record, for PCI functions only. The record bus
//! address, BARs and interrupt routing are not carried over: the report
//! PCI line has no field for them.

use nonos_hwreport::pci::Function;

/// libc broker/types: BUS_KIND_PCI, DEVICE_FLAG_CLAIMED, DEVICE_FLAG_EXTERNAL.
pub const BUS_KIND_PCI: u8 = 1;
pub const FLAG_CLAIMED: u32 = 1 << 0;
pub const FLAG_EXTERNAL: u32 = 1 << 2;

/// The fields of libc DeviceRecord the line is made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub bus_kind: u8,
    pub vendor: u16,
    pub device: u16,
    pub class: u8,
    pub subclass: u8,
    pub progif: u8,
    pub flags: u32,
}

/// None for a device on another bus: the report lists PCI functions.
pub fn function(r: &Record) -> Option<Function> {
    (r.bus_kind == BUS_KIND_PCI).then_some(Function {
        vendor: r.vendor,
        device: r.device,
        class: r.class,
        subclass: r.subclass,
        progif: r.progif,
        claimed: r.flags & FLAG_CLAIMED != 0,
        external: r.flags & FLAG_EXTERNAL != 0,
    })
}
