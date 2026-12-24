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

//! The boot disk the loader names in the DMA record, looked up among the
//! devices of the broker, with its class read from configuration space again at
//! each claim and not taken from the record or the table.

use core::sync::atomic::{AtomicBool, Ordering};

use super::boot_disk_rule::{storage_slot, StorageSlot};
use super::say::say;
use crate::boot::handoff::flags;
use crate::boot::handoff::types::dma_plan::boot_disk;
use crate::drivers::pci::config::ConfigSpace;
use crate::hardware::broker::pci_index;

/// The last look found no disk where the loader named one.
static MISSING: AtomicBool = AtomicBool::new(false);

/// Said once the devices are known and before any claim, so a boot that will
/// have no disk says why even when no storage driver starts.
pub(crate) fn report_boot_disk() {
    if crate::memory::iommu::no_iommu::holds() {
        if let Some(line) = slot().said() {
            say(line);
        }
    }
}

/// Whether this boot goes without a disk since the one the loader named is not
/// there: only with no IOMMU, where the name decides who gets the slot.
pub(crate) fn boot_disk_missing() -> bool {
    MISSING.load(Ordering::Acquire)
}

/// Who may take the storage slot. The record was checked whole when the
/// hand-off was accepted (types/dma_rule.rs), so it names one disk at most.
pub(super) fn slot() -> StorageSlot {
    let handoff = crate::boot::handoff::get_handoff().filter(|h| h.has_flag(flags::DMA_HANDOFF));
    let Some(key) = handoff.and_then(|h| boot_disk(&h.dma)) else {
        return storage_slot(false, None, None);
    };
    let found = pci_index::all().into_iter().find(|h| {
        let a = h.address;
        (a.segment, a.bus, a.device << 3 | a.function) == key
    });
    let class = found.and_then(|h| {
        let cfg = ConfigSpace::new(h.address);
        let there = cfg.vendor_id().is_ok_and(|v| v != 0xFFFF);
        cfg.class_code().ok().filter(|_| there)
    });
    let slot = storage_slot(true, found.map(|h| h.device_id), class);
    MISSING.store(slot.opens_to_none(), Ordering::Release);
    slot
}
