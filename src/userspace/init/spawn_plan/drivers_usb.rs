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

//! The USB class driver spawn plan: hub, HID, mass storage, video, CDC ACM,
//! microphone, smart card, FIDO and Bluetooth drivers, after their host
//! controllers.

// The Bluetooth host, last of the class drivers, beside this file.
#[path = "drivers_bt.rs"]
mod drivers_bt;

/// The class drivers; their hosts spawn earlier (orchestrator.rs).
pub(super) fn spawn() {
    super::drivers_usb_hub::spawn();
    spawn_usb_hid();
    spawn_usb_msc();
    super::drivers_uvc::spawn();
    super::drivers_cdc_acm::spawn();
    super::drivers_usb_mic::spawn();
    super::drivers_ccid::spawn();
    super::drivers_fido::spawn();
    drivers_bt::spawn();
}

#[cfg(feature = "nonos-capsule-driver-usb-hid")]
fn spawn_usb_hid() {
    use crate::userspace::capsule_driver_usb_hid as c;
    super::boot::capsule(
        "DRIVER-USB-HID",
        "driver_usb_hid",
        c::spawn_driver_usb_hid_capsule,
        c::shared_state,
    );
}

#[cfg(not(feature = "nonos-capsule-driver-usb-hid"))]
fn spawn_usb_hid() {}

/*
 * Whether a mass-storage device is plugged in is known only once a USB
 * host driver has enumerated its ports, after this plan has run. So the
 * driver starts wherever a USB host is, looks for its device itself within
 * a bounded window, and tells the block layer "no device" if it finds none.
 */
#[cfg(feature = "nonos-capsule-driver-usb-msc")]
fn spawn_usb_msc() {
    use crate::userspace::capsule_driver_usb_msc as c;
    if !super::usb_host::usb_host() {
        crate::sys::bringup::not_spawned("DRIVER-USB-MSC", "no USB host present");
        return;
    }
    super::boot::capsule(
        "DRIVER-USB-MSC",
        "driver_usb_msc",
        c::spawn_driver_usb_msc_capsule,
        c::shared_state,
    );
}

#[cfg(not(feature = "nonos-capsule-driver-usb-msc"))]
fn spawn_usb_msc() {}
