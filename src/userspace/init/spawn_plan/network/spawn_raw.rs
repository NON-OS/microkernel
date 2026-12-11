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

//! Lab build network spawns: `spawn_raw` starts `net.raw` after the lab
//! card driver, and `spawn_probe` starts the lab probe after `net.raw`,
//! each only when its feature is on.

/* net.raw, the raw sockets of a lab build: after the driver of the lab card, which the
 * drivers start before the network does. No other build has it. */
#[cfg(feature = "nonos-capsule-net-raw")]
pub(super) fn spawn_raw() {
    use crate::userspace::capsule_net_raw as c;
    super::super::boot::capsule("NET-RAW", "net_raw", c::spawn_net_raw_capsule, c::shared_state);
}

/* The lab probe, after net.raw, which it scans the lab through. */
#[cfg(feature = "nonos-capsule-lab-probe")]
pub(super) fn spawn_probe() {
    use crate::userspace::capsule_lab_probe as c;
    super::super::boot::capsule(
        "LAB-PROBE",
        "lab_probe",
        c::spawn_lab_probe_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-lab-probe"))]
pub(super) fn spawn_probe() {}

#[cfg(not(feature = "nonos-capsule-net-raw"))]
pub(super) fn spawn_raw() {}
