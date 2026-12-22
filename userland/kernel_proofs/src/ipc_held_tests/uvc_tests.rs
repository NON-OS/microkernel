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
//! The camera driver: a client of every USB host, started after the hub
//! walker, on the ports it was given, asking for no device of its own. It
//! asks the kernel about CameraCapture at every open and start, and its
//! endpoint is held to no one until the project names a client.

use super::common::owner;
use super::held::{callers_of, endpoint_admits};
use super::usb_hosts::USB_HOSTS;

const SPAWN: &str = include_str!("../../../../src/hardware/uvc_capsule/spawn.rs");

#[test]
fn the_camera_driver_starts_after_the_hub_walker_where_a_host_is() {
    let usb = include_str!("../../../../src/userspace/init/spawn_plan/drivers_usb.rs");
    let at = |s: &str| usb.find(s).expect(s);
    assert!(at("drivers_usb_hub::spawn();") < at("drivers_uvc::spawn();"));
    let plan = include_str!("../../../../src/userspace/init/spawn_plan/drivers_uvc.rs");
    assert!(plan.contains("if !super::usb_host::usb_host() {"));
    for line in [
        "const SERVICE_NAME: &str = \"driver.uvc0\";",
        "const SERVICE_PORT: u32 = 4518;",
        "const REPLY_PORT: u32 = 4519;",
        "const REPLY_INBOX: &str = \"endpoint.4294967480\";",
    ] {
        assert!(SPAWN.contains(line), "{line}");
    }
}

#[test]
fn the_camera_driver_asks_for_no_device_and_no_camera_bit() {
    for absent in ["Mmio", "Dma", "Irq", "Pio", "Driver", "DeviceEnum", "Camera"] {
        assert!(!SPAWN.contains(&format!("Capability::{absent}")), "it asks for {absent}");
    }
}

#[test]
fn the_camera_driver_reaches_every_host_and_its_gate_is_its_own() {
    for host in USB_HOSTS {
        assert!(endpoint_admits(host, None, owner(&["driver.uvc0"])), "{host}");
    }
    assert_eq!(callers_of("driver.uvc0"), Some(&[][..]), "no capsule is named yet");
    let others = owner(&["app.terminal", "app.browser", "compositor", "desktop_shell"]);
    assert!(!endpoint_admits("driver.uvc0", None, others), "a capsule reaches it");
}
