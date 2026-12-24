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

//! The input driver spawn plan: the PS/2 input driver capsule and that of
//! the keyboard of an Apple silicon Mac, each started through
//! `boot::capsule` when its feature is on.

pub(super) fn spawn() {
    spawn_ps2_input();
    spawn_apple_hid();
}

#[cfg(feature = "nonos-capsule-driver-ps2-input")]
fn spawn_ps2_input() {
    use crate::hardware::ps2_kbd_capsule as c;
    super::boot::capsule(
        "DRIVER-PS2-INPUT",
        "driver_ps2_input",
        c::spawn_driver_ps2_input_capsule,
        c::shared_state,
    );
}

#[cfg(not(feature = "nonos-capsule-driver-ps2-input"))]
fn spawn_ps2_input() {}

/// Started where the device tree describes MTP, up or not: the driver waits
/// for its relay.
#[cfg(feature = "nonos-capsule-driver-apple-hid")]
fn spawn_apple_hid() {
    use crate::hardware::apple_hid_capsule as c;
    if !crate::arch::apple_hid_described() {
        crate::sys::bringup::not_spawned("DRIVER-APPLE-HID", "no Apple keyboard described");
        return;
    }
    let s = c::spawn_driver_apple_hid_capsule;
    super::boot::capsule("DRIVER-APPLE-HID", "driver_apple_hid", s, c::shared_state);
}

#[cfg(not(feature = "nonos-capsule-driver-apple-hid"))]
fn spawn_apple_hid() {}
