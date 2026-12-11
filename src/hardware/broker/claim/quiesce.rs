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

//! Bus master shutoff for released devices: `stop_bus_master` clears Bus
//! Master Enable and logs the readback; `stop_bus_master_quietly` does it
//! silently ahead of DMA teardown.

use crate::drivers::pci::config::ConfigSpace;
use crate::drivers::pci::constants::CMD_BUS_MASTER;

/*
 * Stop a released device from mastering the bus. A driver turns Bus Master
 * Enable on through the config-write allowlist, and nothing turned it off:
 * a device whose driver exited kept its DMA running. With an IOMMU the
 * detach that follows denies it; without one, which is most machines, this
 * write is the only thing that stops it reaching all of memory.
 */
pub(super) fn stop_bus_master(device_id: u64) {
    // A device with no config space has a stop of its own instead.
    if super::quiesce_other::stopped(device_id) {
        return;
    }
    let Some(handle) = crate::hardware::broker::pci_index::lookup(device_id) else {
        return;
    };
    let cfg = ConfigSpace::new(handle.address);
    // Every caller stops while its own entry still names the device, so no
    // newer claim can be stopped. Read back, so the log says what the
    // device holds.
    let done = cfg.update_command(|c| c & !CMD_BUS_MASTER).is_ok();
    let off = done && matches!(cfg.is_bus_master_enabled(), Ok(false));
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[BROKER] released device ").hex(device_id);
    l.str(if off { b" bus master off" } else { b" bus master STILL ON" }).end();
}

/*
 * The same write, ahead of the grants' teardown and without the log line the
 * release itself prints. `MkDeviceRelease` frees the device DMA frames before
 * it drops the claim, and the release of the claim is where bus mastering used to
 * stop: without an IOMMU the device could still write into frames already
 * handed to someone else in between. Only the holder may ask.
 */
pub(in crate::hardware::broker) fn stop_bus_master_quietly(device_id: u64) {
    if super::quiesce_other::stopped(device_id) {
        return;
    }
    let Some(handle) = crate::hardware::broker::pci_index::lookup(device_id) else {
        return;
    };
    let cfg = ConfigSpace::new(handle.address);
    let _ = cfg.update_command(|c| c & !CMD_BUS_MASTER);
    /*
     * Read it back before the caller frees a frame. A configuration write
     * through ECAM or a VMD window is posted, so it may not have reached the
     * device yet; and writes the device posted before it stopped are still in
     * the fabric. The completion of a read cannot pass either of them (PCIe 5.0,
     * 2.4.1, ordering rules), so once it returns they have landed.
     */
    if !matches!(cfg.is_bus_master_enabled(), Ok(false)) {
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[BROKER] device ").hex(device_id);
        l.str(b" bus master STILL ON before its frames are freed").end();
    }
}
