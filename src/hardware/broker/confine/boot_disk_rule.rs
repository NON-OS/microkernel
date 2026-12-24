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

//! Which storage controller the unconfined slot is kept for (NKA-2026-030).
//! A loader read from a disk names the controller of that disk in the DMA
//! record (types/dma.rs, `DMA_REASON_BOOT_DISK`), and then no other controller
//! takes the slot, whichever driver asks first. The name only narrows: the
//! device must be a mass-storage controller by what its configuration space
//! reads now, and where it is not, or nothing answers there, no controller
//! takes the slot at all. With no name, after a network or USB start, the
//! first controller claimed takes it (unconfined_rule.rs). Pure.

use super::unconfined_rule::MASS_STORAGE;

/// Who may take the storage slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StorageSlot {
    /// The record names no boot disk: the first controller claimed.
    First,
    /// The broker id of the controller the loader was read through.
    Only(u64),
    /// The record names a function no device answers at.
    Gone,
    /// The record names a function that is no mass-storage controller.
    NotStorage,
}

impl StorageSlot {
    /// No controller at all may take the slot: the boot has no disk.
    pub(crate) const fn opens_to_none(self) -> bool {
        matches!(self, StorageSlot::Gone | StorageSlot::NotStorage)
    }

    /// The line of the boot log for a start from a disk.
    pub(crate) const fn said(self) -> Option<&'static [u8]> {
        match self {
            StorageSlot::First => None,
            StorageSlot::Only(_) => Some(b"the storage slot is kept for the boot disk"),
            StorageSlot::Gone => Some(b"boot disk gone: nothing answers where the loader read it; no storage goes unconfined"),
            StorageSlot::NotStorage => Some(b"boot disk gone: another device answers where the loader read it; no storage goes unconfined"),
        }
    }
}

/// `named`: whether the record names a boot disk. `device_id`: the broker id
/// of the function it names, if the broker has it. `class`: the base class its
/// configuration space reads, if anything answers.
pub(crate) const fn storage_slot(
    named: bool,
    device_id: Option<u64>,
    class: Option<u8>,
) -> StorageSlot {
    if !named {
        return StorageSlot::First;
    }
    match (device_id, class) {
        (Some(id), Some(MASS_STORAGE)) => StorageSlot::Only(id),
        (Some(_), Some(_)) => StorageSlot::NotStorage,
        _ => StorageSlot::Gone,
    }
}

/// Why `device_id`, a mass-storage controller, may not ask for the slot; None
/// when it may.
pub(crate) const fn kept_from(slot: StorageSlot, device_id: u64) -> Option<&'static [u8]> {
    match slot {
        StorageSlot::First => None,
        StorageSlot::Only(id) if id == device_id => None,
        StorageSlot::Only(_) => {
            Some(b"refused: no IOMMU confines it; the storage slot is kept for the boot disk")
        }
        StorageSlot::Gone => {
            Some(b"refused: the boot disk the loader names is gone; no storage goes unconfined")
        }
        StorageSlot::NotStorage => {
            Some(b"refused: the boot disk the loader names is no disk; no storage goes unconfined")
        }
    }
}
