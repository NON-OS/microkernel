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

//! Which device the no-IOMMU posture may let go unconfined on an image that
//! narrows it (the feature nonos-unconfined-storage-only, which the standard
//! and server profiles build). With no remapping unit in service, a device
//! that sets Bus Master reaches all of memory, the kernel included. The
//! machine still has to read its own disk to boot and to install, so one
//! mass-storage controller (PCI class 01h) may be claimed that way, the first
//! one claimed in the boot, and only that one, again after its driver
//! restarts. Every other bus master (network, USB, Wi-Fi, audio, display) is
//! refused, so a remote sender or a plugged-in device never reaches a driver
//! that can point DMA anywhere.
//!
//! Pure, and written as plain branches so the extraction can take it;
//! unconfined.rs holds the slot and reads the class of the device.

/// PCI base class 01h: mass storage (NVMe, AHCI, IDE, SCSI, UFS, virtio-blk).
pub(crate) const MASS_STORAGE: u8 = 0x01;

/// Whether a claim the posture would let go unconfined may go ahead.
/// `narrowed`: the image narrows the posture. `pci_class`: the device base
/// class, None for a device the table does not hold. `held`: the device
/// that already took the one unconfined slot this boot, if any.
pub(crate) const fn admits(narrowed: bool, pci_class: Option<u8>, held: Option<u64>, device_id: u64) -> bool {
    if !narrowed {
        return true;
    }
    let storage = match pci_class {
        Some(c) => c == MASS_STORAGE,
        None => false,
    };
    if !storage {
        return false;
    }
    match held {
        None => true,
        Some(d) => d == device_id,
    }
}
