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

//! The boot app spawn plan: input proof, about, app store, install, hello,
//! calculator, City and clock, then the work and tool app groups, each
//! through `boot::capsule` when its feature is on.

pub(super) fn spawn() {
    spawn_input_proof();
    spawn_about();
    spawn_app_store();
    spawn_nonos_install();
    spawn_hello();
    spawn_calculator();
    spawn_city();
    spawn_clock();
    super::apps_work::spawn();
    super::apps_tools::spawn();
}

#[cfg(feature = "nonos-capsule-input-proof")]
fn spawn_input_proof() {
    use crate::userspace::capsule_input_proof as c;
    super::boot::capsule(
        "APP-INPUT-PROOF",
        "app_input_proof",
        c::spawn_input_proof_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-input-proof"))]
fn spawn_input_proof() {}

#[cfg(feature = "nonos-capsule-about")]
fn spawn_about() {
    use crate::userspace::capsule_about as c;
    super::boot::capsule("APP-ABOUT", "app_about", c::spawn_about_capsule, c::shared_state);
}
#[cfg(not(feature = "nonos-capsule-about"))]
fn spawn_about() {}

#[cfg(feature = "nonos-capsule-app-store")]
fn spawn_app_store() {
    use crate::userspace::capsule_app_store as c;
    super::boot::capsule("APP-STORE", "app_store", c::spawn_app_store_capsule, c::shared_state);
}
#[cfg(not(feature = "nonos-capsule-app-store"))]
fn spawn_app_store() {}

// The install ritual is console-only and spawns at boot; an image built
// with this feature is a live installer image by definition.
#[cfg(feature = "nonos-capsule-nonos-install")]
fn spawn_nonos_install() {
    use crate::userspace::capsule_nonos_install as c;
    super::boot::capsule(
        "APP-NONOS-INSTALL",
        "app_nonos_install",
        c::spawn_nonos_install_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-nonos-install"))]
fn spawn_nonos_install() {}

#[cfg(feature = "nonos-capsule-hello")]
fn spawn_hello() {
    use crate::userspace::capsule_hello as c;
    super::boot::capsule("APP-HELLO", "app_hello", c::spawn_hello_capsule, c::shared_state);
}
#[cfg(not(feature = "nonos-capsule-hello"))]
fn spawn_hello() {}

#[cfg(feature = "nonos-capsule-calculator")]
fn spawn_calculator() {
    use crate::userspace::capsule_calculator as c;
    super::boot::capsule(
        "APP-CALCULATOR",
        "app_calculator",
        c::spawn_calculator_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-calculator"))]
fn spawn_calculator() {}

#[cfg(feature = "nonos-capsule-city")]
fn spawn_city() {
    use crate::userspace::capsule_city as c;
    super::boot::capsule("APP-CITY", "app_city", c::spawn_city_capsule, c::shared_state);
}
#[cfg(not(feature = "nonos-capsule-city"))]
fn spawn_city() {}

#[cfg(feature = "nonos-capsule-clock")]
fn spawn_clock() {
    use crate::userspace::capsule_clock as c;
    super::boot::capsule("APP-CLOCK", "app_clock", c::spawn_clock_capsule, c::shared_state);
}
#[cfg(not(feature = "nonos-capsule-clock"))]
fn spawn_clock() {}
