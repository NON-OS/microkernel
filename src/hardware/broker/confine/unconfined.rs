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

use super::decide::Verdict;
use super::refuse::{without_domain, Refused};
use super::say::say;
use super::slots::Slots;
use crate::hardware::broker::table::{class_of, flags_of};
use crate::hardware::broker::DEVICE_FLAG_EXTERNAL;

/// The devices holding the storage and the display slot this boot.
static HELD: Slots = Slots::new();

/// `v`: the verdict of the claim for a device with no domain of its own.
pub(super) fn unconfined(device_id: u64, v: Verdict) -> Result<(), Refused> {
    if flags_of(device_id).is_some_and(|f| f & DEVICE_FLAG_EXTERNAL != 0) {
        say(b"refused: behind an external-facing port, and nothing would confine it");
        return Err(Refused);
    }
    if v == Verdict::Unconfined {
        if let Err(why) = HELD.take(class_of(device_id), super::boot_disk::slot, device_id) {
            say(why);
            return Err(Refused);
        }
    }
    without_domain(v)
}
