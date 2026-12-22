// NONOS Operating System (AGPL-3.0-or-later)
//! How a device's `_HID` and `_CID` are read before it is taken as HID over
//! I2C: an empty string is no id, a `_CID` package holds as many ids as its
//! count says, ACPI0C50 is the compatible id as much as PNP0C50 is, and a
//! `_HID` a method returns counts as a named one.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::devices::i2c::parse_hid_devices;
use crate::dsm_aml::pkg;

fn name(seg: &[u8; 4], value: &[u8]) -> Vec<u8> {
    [&[0x08][..], seg, value].concat()
}

fn string(s: &str) -> Vec<u8> {
    [&[0x0D][..], s.as_bytes(), &[0]].concat()
}

fn device(body: &[u8]) -> Vec<u8> {
    [&[0x5B, 0x82][..], &pkg(&[&b"TPD0"[..], body].concat())].concat()
}

#[test]
fn an_empty_hid_string_is_no_id() {
    let body = [name(b"_HID", &string("")), name(b"_CID", &string("PNP0C50"))].concat();
    assert!(parse_hid_devices(&device(&body)).is_empty());
}

#[test]
fn a_cid_package_holds_only_as_many_ids_as_it_counts() {
    let ids = [&[1u8][..], &string("ABCD0001"), &string("PNP0C50")].concat();
    let cid = [&[0x12][..], &pkg(&ids)].concat();
    let body = [name(b"_HID", &string("XXXX0000")), name(b"_CID", &cid)].concat();
    assert!(parse_hid_devices(&device(&body)).is_empty(), "the second id is past the count");
}

#[test]
fn acpi0c50_is_the_compatible_id_too() {
    let body = [name(b"_HID", &string("XXXX0000")), name(b"_CID", &string("ACPI0C50"))].concat();
    let found = parse_hid_devices(&device(&body));
    assert_eq!(found.len(), 1);
    assert_eq!(&found[0].cid, b"ACPI0C50");
}

#[test]
fn a_hid_a_method_returns_counts() {
    let method =
        [&[0x14][..], &pkg(&[&b"_HID"[..], &[0x00, 0xA4], &string("ELAN0718")].concat())].concat();
    let found = parse_hid_devices(&device(&method));
    assert_eq!(found.len(), 1);
    assert_eq!(&found[0].hid, b"ELAN0718");
}
