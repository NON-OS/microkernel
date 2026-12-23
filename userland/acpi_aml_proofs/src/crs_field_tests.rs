// NONOS Operating System (AGPL-3.0-or-later)
//! The `_CRS` fields a touchpad is bound by, each read from where its
//! descriptor puts it: a 10-bit address cut to seven bits, a serial bus of
//! another type read for nothing, a host controller after a longer
//! type-specific block and named up to its NUL, the GPIO community a
//! GpioInt names, a GpioIo lending no pin, the first GpioInt winning, and
//! the byte scan filling what the walk left unset.

use crate::arch::x86_64::acpi::aml::crs::parse_crs;
use crate::arch::x86_64::acpi::aml::types::I2cHidDevice;
use crate::fixtures::crs_buffer;

use alloc::vec::Vec;

fn large(lead: u8, data: &[u8]) -> Vec<u8> {
    [[lead].as_slice(), &(data.len() as u16).to_le_bytes(), data].concat()
}

/// A serial bus of `kind` with `extra` vendor bytes after the slave address,
/// then the controller path.
fn serial_bus(kind: u8, addr: u16, extra: &[u8], source: &[u8]) -> Vec<u8> {
    let type_len = (6 + extra.len()) as u16;
    let mut d = [0u8, 0, kind, 0, 0, 0, 1].to_vec();
    d.extend(
        [&type_len.to_le_bytes()[..], &400_000u32.to_le_bytes(), &addr.to_le_bytes()].concat(),
    );
    d.extend([extra, source, &[0]].concat());
    large(0x8E, &d)
}

fn read(desc: &[u8]) -> I2cHidDevice {
    let mut dev = I2cHidDevice::new([0; 8]);
    parse_crs(&crs_buffer(desc), &mut dev);
    dev
}

#[test]
fn a_ten_bit_address_is_cut_to_its_seven_bits() {
    assert_eq!(read(&serial_bus(1, 0x1A5, b"", b"I2C4")).slave_addr, 0x25);
}

#[test]
fn a_serial_bus_of_another_type_gives_no_address_or_host() {
    let dev = read(&serial_bus(2, 0x15, b"", b"SPI0"));
    assert_eq!((dev.slave_addr, dev.controller), (0, [0; 4]));
}

#[test]
fn the_host_follows_a_longer_type_specific_block() {
    assert_eq!(read(&serial_bus(1, 0x15, b"zz", b"I2C4")).controller, *b"I2C4");
}

/// A GpioInt with one pin: 20 bytes of fields, so the pin table is 23 bytes
/// from the lead byte and the name follows its one pin at 25.
fn gpio_int(pin: u16) -> Vec<u8> {
    let mut d = [0u8; 20];
    d[11..13].copy_from_slice(&23u16.to_le_bytes());
    d[14..16].copy_from_slice(&25u16.to_le_bytes());
    large(0x8C, &[d.as_slice(), &pin.to_le_bytes(), b"GPO0\0"].concat())
}

fn scan(region: &[u8]) -> I2cHidDevice {
    let mut dev = I2cHidDevice::new([0; 8]);
    parse_crs(region, &mut dev);
    dev
}

#[test]
fn a_gpio_int_names_its_community_from_the_lead_byte() {
    let dev = read(&gpio_int(7));
    assert_eq!((dev.has_gpio, dev.gpio_pin, dev.gpio_controller), (true, 7, *b"GPO0"));
}

#[test]
fn the_host_name_stops_at_its_nul() {
    assert_eq!(read(&serial_bus(1, 0x15, b"", b"I2C4\0.XYZ")).controller, *b"I2C4");
}

#[test]
fn a_gpio_io_lends_no_pin() {
    let mut io = gpio_int(3);
    io[3 + 1] = 1;
    assert_eq!(read(&[io, gpio_int(7)].concat()).gpio_pin, 7);
}

#[test]
fn the_first_gpio_int_wins() {
    assert_eq!(read(&[gpio_int(5), gpio_int(7)].concat()).gpio_pin, 5);
}

#[test]
fn a_pin_the_walk_leaves_unset_is_found_by_the_scan() {
    // The GpioInt sits after the Buffer, where the walk never reaches.
    let region = [crs_buffer(&serial_bus(1, 0x15, b"", b"I2C4")), gpio_int(7)].concat();
    let dev = scan(&region);
    assert_eq!((dev.slave_addr, dev.has_gpio, dev.gpio_pin), (0x15, true, 7));
}

#[test]
fn the_scan_goes_on_until_both_fields_are_set() {
    let region = [serial_bus(1, 0x15, b"", b"I2C4"), gpio_int(7)].concat();
    let dev = scan(&region);
    assert_eq!((dev.slave_addr, dev.has_gpio, dev.gpio_pin), (0x15, true, 7));
}
