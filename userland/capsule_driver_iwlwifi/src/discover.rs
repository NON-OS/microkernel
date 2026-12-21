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

//! Finding the adapter: every Intel Wi-Fi function among the broker's
//! device records named, and the one to bring up, or the device ID of one
//! that is there but not run, returned.

use nonos_libc::{slice::broker::device_list, DeviceRecord, BAR_KIND_MMIO, BUS_KIND_PCI};

use crate::pci_match::{is_intel_wifi, Candidate};
use crate::setup::announce;
use crate::verdict::{verdict, Verdict};

const MAX_DEVICES: usize = 96;

#[derive(Clone, Copy)]
pub struct Found {
    pub device_id: u64,
    /// The legacy interrupt pin and line as firmware left them. Either may say
    /// "none" (pin 0, line 0xFF); the bind then goes straight to MSI-X.
    pub irq_pin: u8,
    pub irq_line: u8,
    pub bar0_size: u64,
    pub pci_device: u16,
}

/// The function to bring up (`Ok(Some)`), nothing (`Ok(None)`), or an Intel
/// Wi-Fi function there but not run (`Err`, its device id; `verdict`). Every
/// Intel Wi-Fi function is named on the way (`announce`).
pub fn find_iwlwifi() -> Result<Option<Found>, u16> {
    let mut buf = [DeviceRecord::empty(); MAX_DEVICES];
    let n = device_list(0, &mut buf[..MAX_DEVICES as usize]);
    let records = &buf[..core::cmp::min(n.max(0) as usize, MAX_DEVICES)];
    for c in records.iter().map(candidate).filter(is_intel_wifi) {
        announce(c.device);
    }
    match verdict(records.iter().map(candidate)) {
        Verdict::Run(i) => Ok(Some(found(&records[i]))),
        Verdict::NotRun(device) => Err(device),
        Verdict::Absent => Ok(None),
    }
}

fn found(r: &DeviceRecord) -> Found {
    Found {
        device_id: r.device_id,
        irq_pin: r.irq_pin,
        irq_line: r.irq_line,
        bar0_size: r.bars[0].size,
        pci_device: r.device,
    }
}

// The fields of a broker record the adapter decision reads.
fn candidate(r: &DeviceRecord) -> Candidate {
    let bar0 = r.bars[0];
    Candidate {
        is_pci: r.bus_kind == BUS_KIND_PCI,
        vendor: r.vendor,
        device: r.device,
        class: r.pci_class,
        subclass: r.pci_subclass,
        bar0_mmio: r.bar_count != 0 && bar0.kind == BAR_KIND_MMIO && bar0.size != 0,
    }
}
