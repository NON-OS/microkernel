// NONOS Operating System (AGPL-3.0-or-later)
//! The constants the I2C device scan reads out of AML names and methods: a
//! method's body ends with its package, a `_DSM` answer of Ones is no
//! register, and a QWordConst answer is read whole.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::devices::i2c::parse_hid_devices;
use crate::dsm_aml::{op, GUID};

fn name(seg: &[u8; 4], value: &[u8]) -> Vec<u8> {
    [&[0x08][..], seg, value].concat()
}

fn string(s: &str) -> Vec<u8> {
    [&[0x0D][..], s.as_bytes(), &[0]].concat()
}

fn method(seg: &[u8; 4], terms: &[u8]) -> Vec<u8> {
    op(&[0x14], &[&seg[..], &[0x00], terms].concat())
}

fn device(body: &[u8]) -> Vec<u8> {
    op(&[0x5B, 0x82], &[&b"TPD0"[..], body].concat())
}

/// A touchpad whose `_DSM` returns `answer` for function 1.
fn dsm_answer(answer: &[u8]) -> Option<u16> {
    let guid = op(&[0x11], &[&[0x0A, 0x10][..], &GUID].concat());
    let one = op(&[0xA0], &[&[0x93, 0x6A, 0x01, 0xA4][..], answer].concat());
    let branch = op(&[0xA0], &[&[0x93, 0x68][..], &guid, &one].concat());
    let body = [
        name(b"_HID", &string("SYNA3602")),
        name(b"_CID", &string("PNP0C50")),
        method(b"_DSM", &branch),
    ]
    .concat();
    let found = parse_hid_devices(&device(&body));
    found[0].desc_reg_from_dsm.then_some(found[0].hid_desc_reg)
}

#[test]
fn a_method_body_ends_with_its_package() {
    // A _HID method with no Return, then another method that returns one.
    let body =
        [method(b"_HID", &[0xA3]), method(b"XHID", &[&[0xA4][..], &string("ELAN0718")].concat())]
            .concat();
    assert!(parse_hid_devices(&device(&body)).is_empty());
}

#[test]
fn a_dsm_answer_of_ones_is_no_register_and_a_qword_is_read_whole() {
    assert_eq!(dsm_answer(&[0xFF]), None, "Ones");
    assert_eq!(dsm_answer(&[&[0x0E][..], &0x20u64.to_le_bytes()].concat()), Some(0x20));
}
