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

//! DMA that reaches a device with no IOMMU domain confining it.
//!
//! Where a remapping unit is in service, a device starts in the blocked
//! domain, or in a domain holding only its own reserved regions
//! (src/arch/x86_64/iommu/unit/bringup/assign.rs), and reaches nothing else
//! until it is claimed; a `MkDmaMap` grant is then an IOVA mapped into the
//! claiming device's own domain (src/hardware/broker/confine). Those grants
//! are not counted here.
//!
//! A grant is counted here only when no domain confines its device
//! (src/hardware/broker/dma/map/record.rs): under the no-IOMMU posture
//! (`nonos-dma-unconfined-posture`, a machine whose firmware left the unit
//! off) or the development opt-in (`nonos-dev-unconfined-dma`). Such a grant
//! hands the capsule the buffer's host-physical address and the device can
//! reach any memory. So `enforcing=1` alone does not say every device is
//! held to its grants; the posture line carries this count beside it, and
//! the attestation document binds the pair into what the TPM signs (that it
//! does not yet bind the posture flag itself is ledger H-03).
//!
//! The count is of mappings still in place: a grant adds to it and its
//! release takes it back off.

use core::sync::atomic::{AtomicU32, Ordering};

static IN_PLACE: AtomicU32 = AtomicU32::new(0);

/// Mappings a device can reach with no IOMMU domain confining them, now.
pub fn unconfined_grants() -> u32 {
    IN_PLACE.load(Ordering::Acquire)
}

/// `regions` more mappings were handed to a device with no domain confining them.
pub fn note_unconfined(regions: u32) {
    IN_PLACE.fetch_add(regions, Ordering::AcqRel);
    super::posture::report_again();
}

/// `regions` unconfined mappings were taken back from their device.
pub fn note_unconfined_released(regions: u32) {
    let _ = IN_PLACE
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| Some(n.saturating_sub(regions)));
    super::posture::report_again();
}
