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

//! The PCI device view the kernel serves from a fresh walk of the buses:
//! every device, a lookup by vendor and device id, and a `PciManager` built
//! for one closure. A fresh walk, not a cached table, so a caller that asks
//! again sees a device that came up since, and nothing stale can be served.

extern crate alloc;

use alloc::vec::Vec;

use super::super::error::Result;
use super::super::types::PciDevice;
use super::device::PciManager;
use super::probe::enumerate_all_buses;

pub fn scan_and_collect() -> Vec<PciDevice> {
    enumerate_all_buses()
}

pub fn scan_and_collect_safe() -> Result<Vec<PciDevice>> {
    Ok(scan_and_collect())
}

pub fn find_device_by_id(vendor_id: u16, device_id: u16) -> Option<PciDevice> {
    scan_and_collect()
        .into_iter()
        .find(|d| d.vendor_id() == vendor_id && d.device_id_value() == device_id)
}

/// Run `f` over a manager holding the devices of a walk made for this call.
/// Always `Some`: the walk cannot fail, it only finds what is there.
pub fn with_manager<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&PciManager) -> R,
{
    Some(f(&PciManager::scanned(scan_and_collect())))
}
