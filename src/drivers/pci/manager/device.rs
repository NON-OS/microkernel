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

//! `PciManager`: the enumerated device list with readiness, bridge
//! listing and statistics.

extern crate alloc;

use alloc::vec::Vec;

use super::super::stats::PciStats;
use super::super::types::PciDevice;

pub struct PciManager {
    pub(super) devices: Vec<PciDevice>,
    pub(super) initialized: bool,
}

impl PciManager {
    pub(super) fn scanned(devices: Vec<PciDevice>) -> Self {
        Self { devices, initialized: true }
    }

    pub fn is_ready(&self) -> bool {
        self.initialized
    }

    pub fn devices(&self) -> &[PciDevice] {
        &self.devices
    }

    pub fn find_bridges(&self) -> Vec<&PciDevice> {
        self.devices.iter().filter(|d| d.is_bridge()).collect()
    }

    pub fn get_stats(&self) -> PciStats {
        let mut stats = PciStats::snapshot();
        stats.total_devices = self.devices.len() as u64;

        for device in &self.devices {
            *stats.devices_by_class.entry(device.class()).or_insert(0) += 1;
            *stats.devices_by_vendor.entry(device.vendor_id()).or_insert(0) += 1;
        }

        stats
    }
}
