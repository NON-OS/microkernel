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

//! The input probe fleet: input router, compositor and the input probe
//! capsule, each through `boot::capsule` when its feature is on.

pub(super) fn spawn() {
    spawn_input_router();
    spawn_compositor();
    spawn_probe();
}

#[cfg(feature = "nonos-capsule-input-router")]
fn spawn_input_router() {
    use crate::userspace::capsule_input_router as c;
    super::boot::capsule(
        "INPUT-ROUTER",
        "input_router",
        c::spawn_input_router_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-input-router"))]
fn spawn_input_router() {}

#[cfg(feature = "nonos-capsule-compositor")]
fn spawn_compositor() {
    use crate::userspace::capsule_compositor as c;
    super::boot::capsule("COMPOSITOR", "compositor", c::spawn_compositor_capsule, c::shared_state);
}
#[cfg(not(feature = "nonos-capsule-compositor"))]
fn spawn_compositor() {}

#[cfg(feature = "nonos-capsule-input-probe")]
fn spawn_probe() {
    use crate::userspace::capsule_input_probe as c;
    super::boot::capsule(
        "INPUT-PROBE",
        "input_probe",
        c::spawn_input_probe_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-input-probe"))]
fn spawn_probe() {}
