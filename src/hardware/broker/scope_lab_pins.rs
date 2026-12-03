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

//! A lab build's location pins. scope_table.rs hands them on, so scope.rs
//! reads them as table::PINS.

use super::pin::Pin;

/*
 * A lab build runs two virtio-net drivers. Each row admits virtio-net by id,
 * and the pins split them by location: the lab card, at the location the
 * kernel was built with, to driver.virtio_net1 alone, and every other one to
 * the uplink driver, so neither can claim the other's (kernel_proofs::
 * driver_scope). Any other build pins nothing and has no virtio_net1 row.
 */
#[cfg(feature = "nonos-lab-raw-net")]
pub(super) const PINS: &[Pin] = &[
    ("driver.virtio_net0", crate::hardware::broker::lab_nic::LAB_NIC, false),
    ("driver.virtio_net1", crate::hardware::broker::lab_nic::LAB_NIC, true),
];
#[cfg(not(feature = "nonos-lab-raw-net"))]
pub(super) const PINS: &[Pin] = &[];
