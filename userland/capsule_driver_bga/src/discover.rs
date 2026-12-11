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

use nonos_libc::{slice::broker::device_list, DeviceRecord, BAR_KIND_MMIO, BUS_KIND_PCI};

use crate::constants::{
    CLASS_DISPLAY, DEVICE_BGA, FB_BAR, PCI_CLASS_DISPLAY, REG_BAR, REG_BAR_MIN, VENDOR_QEMU_BOCHS,
};

/// The device list holds ACPI and fabricated records beside PCI functions;
/// at 32 a machine with more stopped short of the device behind a root port.
const MAX_DEVICES: usize = 128;

#[derive(Debug, Clone, Copy)]
pub struct Found {
    pub device_id: u64,
    pub fb_size: u64,
    pub reg_size: u64,
}

/// The stdvga of QEMU with its register BAR (machine types since 1.3). An adapter
/// reached only through I/O ports 0x1ce/0x1cf is not served: no Pio.
pub fn find_bga() -> Option<Found> {
    let mut buf = [DeviceRecord::empty(); MAX_DEVICES];
    let n = device_list(CLASS_DISPLAY, &mut buf[..MAX_DEVICES as usize]);
    if n <= 0 {
        return None;
    }
    for r in &buf[..core::cmp::min(n as usize, MAX_DEVICES)] {
        let fb = r.bars[FB_BAR as usize];
        let reg = r.bars[REG_BAR as usize];
        if r.bus_kind == BUS_KIND_PCI
            && r.pci_class == PCI_CLASS_DISPLAY
            && r.vendor == VENDOR_QEMU_BOCHS
            && r.device == DEVICE_BGA
            && r.bar_count > REG_BAR
            && fb.kind == BAR_KIND_MMIO
            && reg.kind == BAR_KIND_MMIO
            && fb.size > 0
            && reg.size >= REG_BAR_MIN
        {
            return Some(Found { device_id: r.device_id, fb_size: fb.size, reg_size: reg.size });
        }
    }
    None
}
