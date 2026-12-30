// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The USB host controllers start in the High band with the storage drivers
//! that move every sector through them (install/priority.rs): a host left in
//! Normal kept a High driver.usb_msc0 waiting behind every runnable capsule.

#[path = "../../../../src/services/registry/usb_hosts.rs"]
mod usb_hosts;

const PRIORITY: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/priority.rs"
);

/// The expression that decides the High band, and the High return after it.
fn banded() -> &'static str {
    let at = PRIORITY.find("let banded = ").expect("the band rule");
    let end = at + PRIORITY[at..].find(';').expect("its end");
    &PRIORITY[at..end]
}

#[test]
fn every_usb_host_starts_in_the_band_of_the_storage_it_serves() {
    assert!(PRIORITY.contains("use crate::services::registry::usb_hosts::USB_HOSTS;"));
    assert!(banded().contains("USB_HOSTS.contains(&name)"), "{}", banded());
    let rule = PRIORITY.find("let banded = ").expect("the band rule");
    let high = PRIORITY[rule..].find("Priority::High").expect("High");
    let normal = PRIORITY[rule..].find("Priority::Normal").expect("Normal");
    assert!(high < normal, "a banded capsule is High");
    let storage = PRIORITY.find("const STORAGE_PATH").expect("the storage band");
    assert!(PRIORITY[storage..].contains("\"driver.usb_msc0\""), "the stick driver is High");
    assert!(usb_hosts::USB_HOSTS.contains(&"driver.xhci0"));
}
