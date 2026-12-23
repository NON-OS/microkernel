// NONOS Operating System (AGPL-3.0-or-later)
//! The resource fields read beside the address and pin: ConnectionSpeed and
//! 10-bit addressing from the I2cSerialBus with the chosen address, trigger
//! and polarity from the GpioInt with the chosen pin, the first Extended IRQ
//! with a line, and the scope a Device sits in. A vendor descriptor hiding a
//! decoy is stepped over by the `_CRS` walk but seen by the byte scan here,
//! so only a matching descriptor may lend its fields.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::devices::i2c::{parse_hid_devices, HidInterrupt, I2cHidDevice};
use crate::i2c_aml::{
    buffer, cat, device, eisa, ext_irq, gpio_int, i2c_bus, large, name, scope, string, template,
    PNP0C50,
};

fn pad(descs: &[Vec<u8>]) -> Vec<u8> {
    large(0x84, &descs.concat())
}

fn one(crs: &[Vec<u8>]) -> I2cHidDevice {
    let body = cat(&[
        &name(b"_HID", &string("ELAN0001")),
        &name(b"_CID", &eisa(PNP0C50)),
        &name(b"_CRS", &template(crs)),
    ]);
    let found = parse_hid_devices(&device(b"TPD0", &body));
    assert_eq!(found.len(), 1);
    found.into_iter().next().unwrap()
}

fn gpio(dev: &I2cHidDevice) -> (bool, bool) {
    match dev.interrupt {
        HidInterrupt::Gpio { pin: 18, level, active_high } => (level, active_high),
        other => panic!("{other:?}"),
    }
}

#[test]
fn speed_comes_from_the_bus_with_the_chosen_address() {
    let d = one(&[pad(&[i2c_bus(0x55, 100_000, "")]), i2c_bus(0x2C, 400_000, "")]);
    assert_eq!((d.slave_addr, d.speed_hz), (0x2C, 400_000));
}

#[test]
fn the_first_bus_with_that_address_wins() {
    let d = one(&[i2c_bus(0x2C, 400_000, ""), i2c_bus(0x2C, 1_000_000, "")]);
    assert_eq!(d.speed_hz, 400_000);
}

#[test]
fn a_bus_at_an_odd_offset_is_read() {
    // One-byte small descriptor first, so the bus lead sits at an odd offset.
    let d = one(&[alloc::vec![0x20], i2c_bus(0x2C, 400_000, "")]);
    assert_eq!(d.speed_hz, 400_000);
    let d = one(&[alloc::vec![0x20, 0x20], i2c_bus(0x2C, 400_000, "")]);
    assert_eq!(d.speed_hz, 400_000);
}

#[test]
fn ten_bit_addressing_is_bit_zero_of_the_type_flags() {
    for (flags, ten_bit) in [(1u8, true), (2, false)] {
        let mut bus = i2c_bus(0x2C, 400_000, "");
        bus[3 + 4] = flags;
        assert_eq!(one(&[bus]).ten_bit, ten_bit, "{flags}");
    }
}

#[test]
fn trigger_comes_from_the_gpio_int_with_the_chosen_pin() {
    let d = one(&[pad(&[gpio_int(9, 0b001, "")]), gpio_int(18, 0b010, "")]);
    assert_eq!(gpio(&d), (true, false));
}

#[test]
fn a_gpio_io_with_the_same_pin_lends_nothing() {
    let mut io = gpio_int(18, 0b001, "");
    io[3 + 1] = 1;
    assert_eq!(gpio(&one(&[io, gpio_int(18, 0b010, "")])), (true, false));
}

#[test]
fn both_edges_is_not_active_high() {
    assert_eq!(gpio(&one(&[gpio_int(18, 0b101, "")])), (false, false));
}

#[test]
fn an_irq_descriptor_with_no_line_is_passed_over() {
    let mut empty = ext_irq(0x99, 0x00);
    empty[3 + 1] = 0;
    let d = one(&[i2c_bus(0x2C, 400_000, ""), empty, ext_irq(0x33, 0x00)]);
    assert_eq!(d.interrupt, HidInterrupt::Apic { gsi: 0x33, level: true, active_high: true });
}

#[test]
fn a_stray_scope_byte_cannot_reach_past_its_device() {
    // A 0x10 inside TPD0's buffer whose length runs to the end of the block
    // would, if believed, become the scope of the root device after it.
    let stray = buffer(&[0x10, 0x40, 0x00, b'F', b'A', b'K', b'E']);
    let tpd0 = cat(&[&name(b"_HID", &string("INT33D5")), &name(b"XBUF", &stray)]);
    let tpd1 = cat(&[
        &name(b"_HID", &string("ELAN0001")),
        &name(b"_CID", &eisa(PNP0C50)),
        &name(b"_CRS", &template(&[i2c_bus(0x2C, 400_000, "")])),
    ]);
    let mut aml = cat(&[&scope(b"I2C1", &device(b"TPD0", &tpd0)), &device(b"TPD1", &tpd1)]);
    let at = aml.windows(3).position(|w| w == [0x10, 0x40, 0x00]).unwrap() + 1;
    let len = aml.len() - at;
    (aml[at], aml[at + 1]) = (0x40 | (len & 0xF) as u8, (len >> 4) as u8);
    let found = parse_hid_devices(&aml);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].controller, [0; 4]);
}
