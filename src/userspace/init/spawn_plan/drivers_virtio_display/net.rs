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

//! The virtio-net drivers: the uplink's, and a lab build's second, for the
//! lab card. Apart from the display drivers so each file stays short.

#[cfg(feature = "nonos-capsule-driver-virtio-net")]
pub(super) fn spawn_net() {
    use crate::hardware::inventory::HardwareFamily;
    use crate::hardware::virtio_net_capsule as c;
    if !super::super::device_present::present("DRIVER-VIRTIO-NET", HardwareFamily::NetworkVirtio) {
        return;
    }
    super::super::boot::capsule(
        "DRIVER-VIRTIO-NET",
        "driver_virtio_net",
        c::spawn_driver_virtio_net_capsule,
        c::shared_state,
    );
    spawn_lab_net();
}

/* A lab build's second virtio-net driver, for the lab card (virtio_net_capsule/lab.rs). */
#[cfg(all(feature = "nonos-capsule-driver-virtio-net", feature = "nonos-lab-raw-net"))]
fn spawn_lab_net() {
    use crate::hardware::virtio_net_capsule as c;
    super::super::boot::capsule(
        "DRIVER-VIRTIO-NET-LAB",
        "driver_virtio_net_lab",
        c::spawn_driver_virtio_net_lab_capsule,
        c::lab_state,
    );
}
#[cfg(all(feature = "nonos-capsule-driver-virtio-net", not(feature = "nonos-lab-raw-net")))]
fn spawn_lab_net() {}
#[cfg(not(feature = "nonos-capsule-driver-virtio-net"))]
pub(super) fn spawn_net() {}
