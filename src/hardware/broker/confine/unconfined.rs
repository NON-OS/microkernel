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
//! A claim no remapping unit can confine. Under the development opt-in a
//! device then goes ahead on physical addresses, said and counted on the
//! posture line; otherwise it is refused (decide.rs). A device behind an
//! external-facing port (the flag of F-36) is refused even then: whoever reached
//! the connector chose it, and it is not handed all of memory. This is the
//! IOMMU half of F 26; a dock NIC or disk works on a machine whose
//! remapping unit confines it, and only there.

use core::sync::atomic::{AtomicU64, Ordering};

use super::decide::Verdict;
use super::refuse::{without_domain, Refused};
use super::say::say;
use super::unconfined_rule::{admits, slot_of};
use crate::hardware::broker::table::{class_of, flags_of};
use crate::hardware::broker::DEVICE_FLAG_EXTERNAL;

/// The devices holding the storage and the display slot this boot; FREE
/// while none does.
const FREE: u64 = u64::MAX;
static HELD: [AtomicU64; 2] = [AtomicU64::new(FREE), AtomicU64::new(FREE)];

/// `v`: the verdict of the claim for a device with no domain of its own.
pub(super) fn unconfined(device_id: u64, v: Verdict) -> Result<(), Refused> {
    if flags_of(device_id).is_some_and(|f| f & DEVICE_FLAG_EXTERNAL != 0) {
        say(b"refused: behind an external-facing port, and nothing would confine it");
        return Err(Refused);
    }
    if v == Verdict::Unconfined && !take_slot(device_id) {
        say(b"refused: no IOMMU confines it; only one storage and one display controller may, or every device with no DMA protection chosen in the boot menu");
        return Err(Refused);
    }
    without_domain(v)
}

/// Whether `device_id` may hold the unconfined slot, taking it if free. The
/// slot is taken once and kept for the boot, so a driver that restarts gets
/// its controller back and no other device ever gets it.
fn take_slot(device_id: u64) -> bool {
    let narrowed = !crate::memory::iommu::no_iommu::wide_open();
    let class = class_of(device_id);
    let Some(slot) = slot_of(class).map(|i| &HELD[i]) else {
        return admits(narrowed, class, None, device_id);
    };
    let held = match slot.load(Ordering::Acquire) {
        FREE => None,
        d => Some(d),
    };
    if !admits(narrowed, class, held, device_id) {
        return false;
    }
    if !narrowed || held.is_some() {
        return true;
    }
    match slot.compare_exchange(FREE, device_id, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => true,
        Err(other) => other == device_id,
    }
}
