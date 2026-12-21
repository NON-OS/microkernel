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

//! Finding the part: the first PCI Ethernet function among the broker's
//! device records that this driver takes, with its memory BAR.

mod bar_mmio;
mod support;

use self::bar_mmio::first_mmio_bar;
use self::support::is_supported;
use nonos_libc::{slice::broker::device_list, DeviceRecord};

/// The device list holds ACPI and fabricated records beside PCI functions;
/// at 32 a machine with more stopped short of the device behind a root port.
const MAX_DEVICES: usize = 128;

#[derive(Debug, Clone, Copy)]
pub struct Found {
    pub device_id: u64,
    /// The PCI device id, which tells a 10/100 RTL810x board apart.
    pub pci_device: u16,
    pub bar_index: u8,
    pub bar_size: u64,
}

pub fn find_rtl8169() -> Option<Found> {
    let mut buf = [DeviceRecord::empty(); MAX_DEVICES];
    let n = device_list(0, &mut buf[..MAX_DEVICES]);
    if n <= 0 {
        return None;
    }
    for r in &buf[..core::cmp::min(n as usize, MAX_DEVICES)] {
        if !is_supported(r) {
            continue;
        }
        // Interrupt routing is not asked for: the driver polls. UEFI firmware
        // often leaves Interrupt Line at 0xFF, and filtering on it skipped a
        // present card as absent on exactly the PCs this driver is for.
        if let Some((bar_index, bar_size)) = first_mmio_bar(r) {
            return Some(Found {
                device_id: r.device_id,
                pci_device: r.device,
                bar_index,
                bar_size,
            });
        }
    }
    None
}
