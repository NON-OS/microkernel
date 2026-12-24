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

//! The two slots of the no-IOMMU posture, one storage and one display
//! controller, as they are taken. No hardware is read here, so the host proofs
//! run it as it is.

use core::sync::atomic::{AtomicU64, Ordering};

use super::boot_disk_rule::{kept_from, StorageSlot};
use super::unconfined_rule::{admits, slot_of, MASS_STORAGE};

/// No device holds the slot yet.
const FREE: u64 = u64::MAX;
const ONE_OF_EACH: &[u8] =
    b"refused: no IOMMU confines it; only one storage and one display controller may";

/// The device in each slot, storage first.
pub(crate) struct Slots([AtomicU64; 2]);

impl Slots {
    pub(crate) const fn new() -> Self {
        Slots([AtomicU64::new(FREE), AtomicU64::new(FREE)])
    }

    /// Give `device_id`, of PCI base class `class`, the slot of its class if it
    /// may have it, or say why not. A slot is taken once and kept for the boot,
    /// so a driver that restarts gets its controller back and no other device
    /// ever gets it. `storage` says who may take the storage slot, asked only
    /// for a mass-storage controller.
    pub(crate) fn take(
        &self,
        class: Option<u8>,
        storage: impl FnOnce() -> StorageSlot,
        device_id: u64,
    ) -> Result<(), &'static [u8]> {
        if class == Some(MASS_STORAGE) {
            if let Some(why) = kept_from(storage(), device_id) {
                return Err(why);
            }
        }
        let slot = slot_of(class).map(|i| &self.0[i]).ok_or(ONE_OF_EACH)?;
        let held = match slot.load(Ordering::Acquire) {
            FREE => None,
            d => Some(d),
        };
        if !admits(class, held, device_id) {
            return Err(ONE_OF_EACH);
        }
        match slot.compare_exchange(FREE, device_id, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => Ok(()),
            Err(holder) if holder == device_id => Ok(()),
            Err(_) => Err(ONE_OF_EACH),
        }
    }
}
