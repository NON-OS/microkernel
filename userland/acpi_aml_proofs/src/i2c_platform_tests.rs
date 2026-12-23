// NONOS Operating System (AGPL-3.0-or-later)
//! HID-over-I2C devices and hosts beside the touchpad path: a device on an
//! APIC line with its trigger and polarity, a device that is not HID over
//! I2C, and an AMD platform controller named with its window.

use crate::arch::x86_64::acpi::devices::i2c::{
    parse_hid_devices, parse_platform_controllers, HidInterrupt,
};
use crate::i2c_aml::{
    cat, device, eisa, ext_irq, i2c_bus, large, name, scope, string, template, PNP0C50,
};

#[test]
fn a_device_on_an_apic_line_reports_its_gsi_trigger_and_polarity() {
    let body = cat(&[
        &name(b"_HID", &string("MSFT0001")),
        &name(b"_CID", &eisa(PNP0C50)),
        // Level, active low: mode bit 1 clear, polarity bit 2 set.
        &name(b"_CRS", &template(&[i2c_bus(0x10, 1_000_000, "\\_SB.I2CA"), ext_irq(0x33, 0x05)])),
    ]);
    let found = parse_hid_devices(&device(b"TPNL", &body));
    assert_eq!(
        found[0].interrupt,
        HidInterrupt::Apic { gsi: 0x33, level: true, active_high: false }
    );
    assert_eq!(&found[0].controller, b"I2CA");
}

#[test]
fn devices_that_are_not_hid_over_i2c_are_ignored() {
    let body = cat(&[
        &name(b"_HID", &string("INT33D5")),
        &name(b"_CRS", &template(&[i2c_bus(0x2C, 400_000, "\\_SB.PCI0.I2C1")])),
    ]);
    assert!(parse_hid_devices(&device(b"HIDD", &body)).is_empty());
}

#[test]
fn an_amd_platform_controller_is_named_with_its_window() {
    let mem = {
        let mut d = alloc::vec![0x01];
        d.extend_from_slice(&0xFEDC_3000u32.to_le_bytes());
        d.extend_from_slice(&0x1000u32.to_le_bytes());
        large(0x86, &d)
    };
    let body = cat(&[&name(b"_HID", &string("AMDI0010")), &name(b"_CRS", &template(&[mem]))]);
    let hosts = parse_platform_controllers(&scope(b"_SB_", &device(b"I2CA", &body)));
    assert_eq!(hosts.len(), 1);
    assert_eq!((&hosts[0].name, hosts[0].mmio_base), (b"I2CA", 0xFEDC_3000));
}
