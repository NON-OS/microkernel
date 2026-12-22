// NONOS Operating System (AGPL-3.0-or-later)
//! The platform I2C host lookup: a host is named only for an I2C host
//! `_HID`, with a Memory32Fixed window whose base is not zero.

use crate::arch::x86_64::acpi::devices::i2c::parse_platform_controllers;
use crate::fixtures::{crs_buffer, device, ext_interrupt, memory32_fixed};

// EISAID compressions of INT33C3 (an Intel I2C host) and PNP0C50 (HID over I2C).
const INT33C3: [u8; 4] = [0x25, 0xD4, 0x33, 0xC3];
const PNP0C50: [u8; 4] = [0x41, 0xD0, 0x0C, 0x50];

#[test]
fn an_intel_host_is_named_with_its_window() {
    let aml = device(b"I2C1", INT33C3, &crs_buffer(&memory32_fixed(0xFE10_3000, 0x1000)));
    let hosts = parse_platform_controllers(&aml);
    assert_eq!(hosts.len(), 1);
    assert_eq!((&hosts[0].name, hosts[0].mmio_base), (b"I2C1", 0xFE10_3000));
}

#[test]
fn no_host_without_a_host_hid_a_window_or_a_base() {
    let window = crs_buffer(&memory32_fixed(0xFE10_3000, 0x1000));
    assert!(
        parse_platform_controllers(&device(b"TPD0", PNP0C50, &window)).is_empty(),
        "a touchpad"
    );
    let no_window = crs_buffer(&ext_interrupt(23));
    assert!(parse_platform_controllers(&device(b"I2C1", INT33C3, &no_window)).is_empty());
    let zero = crs_buffer(&memory32_fixed(0, 0x1000));
    assert!(parse_platform_controllers(&device(b"I2C1", INT33C3, &zero)).is_empty(), "base 0");
}
