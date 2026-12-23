// NONOS Operating System (AGPL-3.0-or-later)
//! Proofs for the HID-over-I2C enumeration (src/arch/x86_64/acpi/devices/i2c)
//! against AML laid out the way laptop firmware writes it: a vendor `_HID`
//! with the PNP0C50 compatible id, Intel reference code's "XXXX0000"
//! placeholder, a `_DSM` naming the descriptor register, a `_CID` package,
//! a static `_STA` of zero, and bytes no firmware wrote.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::devices::i2c::{
    parse_hid_devices, parse_platform_controllers, HidInterrupt, I2cHidDeviceType,
};
use crate::i2c_aml::{
    cat, device, dsm, eisa, gpio_int, i2c_bus, name, pkg, scope, string, template, PNP0C50,
};

fn hp_style_touchpad() -> Vec<u8> {
    let crs =
        template(&[i2c_bus(0x2C, 400_000, "\\_SB.PCI0.I2C4"), gpio_int(18, 0b010, "\\_SB.GPO1")]);
    let body = cat(&[
        &name(b"_HID", &string("SYNA3602")),
        &name(b"_CID", &eisa(PNP0C50)),
        &dsm(&[0x0A, 0x20]),
        &name(b"_CRS", &crs),
    ]);
    scope(b"\\/\x03_SB_PCI0I2C4", &device(b"TPD0", &body))
}

#[test]
fn a_vendor_hid_with_the_pnp0c50_cid_is_found_with_every_static_field() {
    let found = parse_hid_devices(&hp_style_touchpad());
    assert_eq!(found.len(), 1);
    let d = &found[0];
    assert_eq!(&d.hid, b"SYNA3602");
    assert_eq!(&d.cid[..7], b"PNP0C50");
    assert_eq!(d.slave_addr, 0x2C);
    assert_eq!(d.speed_hz, 400_000);
    assert_eq!((d.hid_desc_reg, d.desc_reg_from_dsm), (0x20, true));
    assert_eq!(&d.controller, b"I2C4");
    assert_eq!(&d.gpio_controller, b"GPO1");
    assert_eq!(d.interrupt, HidInterrupt::Gpio { pin: 18, level: true, active_high: false });
    assert_eq!(d.device_type, I2cHidDeviceType::Touchpad);
}

#[test]
fn an_intel_reference_placeholder_hid_is_found_by_its_cid_and_its_scope_names_the_bus() {
    // _HID "XXXX0000" is patched at run time; the template's address is zero
    // and the _DSM returns a name whose static value is zero.
    let crs = template(&[i2c_bus(0x00, 400_000, ""), gpio_int(5, 0b011, "\\_SB.GPO0")]);
    let body = cat(&[
        &name(b"_HID", &string("XXXX0000")),
        &name(b"_CID", &string("PNP0C50")),
        &name(b"HID2", &[0x00]),
        &dsm(b"HID2"),
        &name(b"SBFB", &crs),
    ]);
    let aml = scope(b"\\/\x03_SB_PCI0I2C1", &device(b"TPD0", &body));
    let found = parse_hid_devices(&aml);
    assert_eq!(found.len(), 1);
    let d = &found[0];
    assert_eq!(&d.controller, b"I2C1", "the enclosing scope names the controller");
    assert_eq!((d.hid_desc_reg, d.desc_reg_from_dsm), (0x0001, false));
    assert_eq!(d.slave_addr, 0);
    assert_eq!(d.interrupt, HidInterrupt::Gpio { pin: 5, level: false, active_high: false });
}

#[test]
fn a_dsm_returning_a_named_constant_is_resolved() {
    let body = cat(&[
        &name(b"_HID", &string("ELAN0718")),
        &name(b"HIDA", &[0x0A, 0x01]),
        &dsm(b"HIDA"),
        &name(b"_CRS", &template(&[i2c_bus(0x15, 400_000, "\\_SB.PCI0.I2C0")])),
    ]);
    let found = parse_hid_devices(&device(b"TPD1", &body));
    assert_eq!((found[0].hid_desc_reg, found[0].desc_reg_from_dsm), (0x0001, true));
    assert_eq!(found[0].interrupt, HidInterrupt::None);
}

#[test]
fn a_cid_package_is_searched_and_a_static_sta_of_zero_hides_the_device() {
    let cids = cat(&[&[0x12], &pkg(&cat(&[&[0x02], &string("ALPS0001"), &eisa(PNP0C50)]))]);
    let present = cat(&[
        &name(b"_HID", &string("HPQ8001")),
        &name(b"_CID", &cids),
        &name(b"_CRS", &template(&[i2c_bus(0x2C, 100_000, "\\_SB.PCI0.I2C2")])),
    ]);
    let absent = cat(&[&present, &name(b"_STA", &[0x00])]);
    let aml = cat(&[&device(b"TPDA", &present), &device(b"TPDB", &absent)]);
    let found = parse_hid_devices(&aml);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].speed_hz, 100_000);
}

#[test]
fn the_enumeration_never_panics_on_arbitrary_bytes() {
    let mut x: u32 = 0x1234_5678;
    for len in 0..512usize {
        let mut v = Vec::with_capacity(len);
        for _ in 0..len {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            v.push(x as u8);
        }
        let _ = parse_hid_devices(&v);
        let _ = parse_platform_controllers(&v);
        let mut framed = hp_style_touchpad();
        framed.extend_from_slice(&v);
        assert!(!parse_hid_devices(&framed).is_empty());
    }
}
