// NONOS Operating System (AGPL-3.0-or-later)
//! What the HID-over-I2C enumeration takes from around a Device: the Scope
//! that names its bus, by a parent prefix, a dual name path, or a multi
//! path whose every segment must be well formed; a GpioInt kept in another
//! buffer of the body; and the touchpad guess, which never overrides a
//! listed device type.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::devices::i2c::{
    parse_hid_devices, HidInterrupt, I2cHidDevice, I2cHidDeviceType,
};
use crate::i2c_aml::{
    cat, device, eisa, gpio_int, i2c_bus, name, scope, string, template, PNP0C50,
};

fn pad(hid: &str, extra: &[u8]) -> Vec<u8> {
    cat(&[
        &name(b"_HID", &string(hid)),
        &name(b"_CID", &eisa(PNP0C50)),
        &name(b"_CRS", &template(&[i2c_bus(0x2C, 400_000, "")])),
        extra,
    ])
}

fn only(aml: &[u8]) -> I2cHidDevice {
    let found = parse_hid_devices(aml);
    assert_eq!(found.len(), 1);
    found.into_iter().next().unwrap()
}

fn bus_of(path: &[u8]) -> [u8; 4] {
    only(&scope(path, &device(b"TPD0", &pad("ELAN0001", &[])))).controller
}

#[test]
fn a_parent_prefixed_scope_names_the_bus() {
    assert_eq!(&bus_of(b"^I2C1"), b"I2C1");
}

#[test]
fn a_dual_name_scope_names_the_bus() {
    assert_eq!(&bus_of(b"\\\x2E_SB_I2C1"), b"I2C1");
}

#[test]
fn a_multi_name_scope_with_a_bad_segment_is_not_a_scope() {
    assert_eq!(bus_of(b"\\\x2F\x02sb__I2C1"), [0; 4]);
}

#[test]
fn a_gpio_int_in_another_buffer_of_the_body_is_found() {
    let gpio = name(b"GPIB", &template(&[gpio_int(18, 0b010, "")]));
    let d = only(&device(b"TPD0", &pad("ELAN0001", &gpio)));
    assert_eq!(d.slave_addr, 0x2C);
    assert_eq!(d.interrupt, HidInterrupt::Gpio { pin: 18, level: true, active_high: false });
}

#[test]
fn a_listed_touchscreen_is_not_guessed_a_touchpad() {
    let d = only(&device(b"TSC0", &pad("ELAN2514", &[])));
    assert_eq!(d.device_type, I2cHidDeviceType::Touchscreen);
}
