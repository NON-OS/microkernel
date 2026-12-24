// NONOS Operating System (AGPL-3.0-or-later)
//! The `_HID` id lists and the one `_HID` comparison, which the AML
//! controller search, the device table and the GPIO enumerator all use:
//! every I2C host and GPIO controller is matched, no id is both, and a
//! seven-character EISAID matches only with its zero byte while an
//! eight-character string id matches all eight bytes and no more.

use crate::arch::x86_64::acpi::aml::gpio_enumerate::gpio_controller;
use crate::arch::x86_64::acpi::hid_id::{id_matches, is_i2c_host};

#[test]
fn every_listed_host_matches_in_both_forms() {
    for hid in [b"INT33C2\0", b"INT3447\0", b"AMD0010\0", b"80860F41", b"808622C1", b"AMDI0010"] {
        assert!(is_i2c_host(hid), "{:?}", hid);
    }
}

#[test]
fn a_seven_character_id_needs_its_zero_byte() {
    assert!(id_matches(b"INT33C2\0", b"INT33C2"));
    assert!(!id_matches(b"INT33C2X", b"INT33C2"));
    assert!(!is_i2c_host(b"INT33C2X"));
}

#[test]
fn an_eight_character_id_is_compared_whole() {
    assert!(id_matches(b"AMDI0010", b"AMDI0010"));
    assert!(!id_matches(b"AMDI0011", b"AMDI0010"));
    assert!(!id_matches(b"AMDI0010", b"AMDI001"));
}

#[test]
fn gpio_controllers_and_devices_are_not_i2c_hosts() {
    for hid in [b"INT3450\0", b"AMDI0030", b"PNP0C0A\0", b"MSFT0101", b"SYNA3602", b"ELAN0001"] {
        assert!(!is_i2c_host(hid), "{:?}", hid);
    }
}

#[test]
fn gpio_controllers_matched_by_sideband_entry_or_static_window() {
    for hid in [b"AMDI0030", b"AMD0030\0", b"INT3452\0", b"INTC1083", b"INT34C5\0", b"INTC1057"] {
        assert!(gpio_controller(hid), "{:?}", hid);
    }
    assert!(!gpio_controller(b"INT3452X"), "a seven-character id needs its zero byte");
    assert!(!gpio_controller(b"PNP0C0A\0"));
}

#[test]
fn no_id_is_both_an_i2c_host_and_a_gpio_controller() {
    for hid in [b"INT33C2\0", b"INT3447\0", b"AMD0010\0", b"80860F41", b"808622C1", b"AMDI0010"] {
        assert!(!gpio_controller(hid), "{:?}", hid);
    }
    for hid in [b"AMDI0030", b"AMDI0033", b"INT3452\0", b"INT344B\0", b"INTC1085"] {
        assert!(!is_i2c_host(hid), "{:?}", hid);
    }
}
