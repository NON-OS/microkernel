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

//! Which device the no-IOMMU posture, taken only with the person consent,
//! may let go unconfined (NKA-2026-030). With no remapping unit in service, a
//! device that sets Bus Master reaches all of memory, the kernel included.
//! The machine still has to read its own disk and show a screen, so one
//! mass-storage controller (PCI class 01h) and one display controller (class
//! 03h) may each be claimed that way, the first of its class claimed in the
//! boot, and only that one, again after its driver restarts; after a start from
//! a disk that controller of storage is the one of that disk
//! (boot_disk_rule.rs). Every other bus
//! master (network, USB, Wi-Fi, audio) is refused, so a remote sender or a
//! plugged-in device never reaches a driver that can point DMA anywhere.
//!
//! Pure, and written as plain branches; slots.rs holds the two slots and
//! unconfined.rs reads the class of the device.

/// PCI base class 01h: mass storage (NVMe, AHCI, IDE, SCSI, UFS, virtio-blk).
pub(crate) const MASS_STORAGE: u8 = 0x01;
/// PCI base class 03h: display (VGA, XGA, 3D controllers).
pub(crate) const DISPLAY: u8 = 0x03;

/// The allowlist slot a class takes: 0 storage, 1 display, None for any
/// other class or a device the table does not hold.
pub(crate) const fn slot_of(pci_class: Option<u8>) -> Option<usize> {
    match pci_class {
        Some(MASS_STORAGE) => Some(0),
        Some(DISPLAY) => Some(1),
        _ => None,
    }
}

/// Whether a claim the posture would let go unconfined may go ahead.
/// `pci_class`: the base class of the device. `held`: the device already
/// holding the slot of that class this boot, if any.
pub(crate) const fn admits(pci_class: Option<u8>, held: Option<u64>, device_id: u64) -> bool {
    if slot_of(pci_class).is_none() {
        return false;
    }
    match held {
        None => true,
        Some(d) => d == device_id,
    }
}
