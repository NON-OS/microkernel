// NONOS Operating System (AGPL-3.0-or-later)
//! How a `_CRS` value is unwrapped and walked: each Buffer size encoding,
//! a Buffer behind `Return`, descriptor lengths past one byte, the EndTag,
//! the descriptor cap, and the byte scan used when no Buffer is found. A
//! vendor descriptor hiding a decoy I2cSerialBus tells the two paths apart:
//! the walk steps over it, the byte scan reads the decoy.

use crate::arch::x86_64::acpi::aml::crs::parse_crs;
use crate::arch::x86_64::acpi::aml::types::I2cHidDevice;
use crate::fixtures::i2c_serial_bus;

use alloc::vec::Vec;

const DECOY: u16 = 0x55;
const REAL: u16 = 0x15;

fn large(lead: u8, data: &[u8]) -> Vec<u8> {
    [[lead].as_slice(), &(data.len() as u16).to_le_bytes(), data].concat()
}

/// A vendor-defined large descriptor of 300 bytes, so its length needs both
/// bytes, ending in a decoy I2cSerialBus: a walk that reads the length short
/// steps through the zeros onto the decoy.
fn vendor_decoy() -> Vec<u8> {
    let decoy = i2c_serial_bus(DECOY);
    let payload = [alloc::vec![0u8; 300 - decoy.len()], decoy].concat();
    large(0x84, &payload)
}

/// `BufferOp PkgLength <size> <desc> EndTag`, with the PkgLength encoded in
/// as few bytes as it needs.
fn wrap(size: &[u8], desc: &[u8]) -> Vec<u8> {
    let body = [size, desc, &[0x79, 0]].concat();
    let follow = (1..4).find(|&n| body.len() + 1 + n < 1 << (4 + 8 * n)).unwrap();
    let total = if body.len() < 63 { body.len() + 1 } else { body.len() + 1 + follow };
    let mut pkg = Vec::new();
    if body.len() < 63 {
        pkg.push(total as u8);
    } else {
        pkg.push(((follow as u8) << 6) | (total as u8 & 0x0F));
        pkg.extend((0..follow).map(|k| (total >> (4 + 8 * k)) as u8));
    }
    [[0x11u8].as_slice(), &pkg, body.as_slice()].concat()
}

fn address(crs: &[u8]) -> u16 {
    let mut dev = I2cHidDevice::new([0; 8]);
    parse_crs(crs, &mut dev);
    dev.slave_addr
}

fn decoy_then_real() -> Vec<u8> {
    [vendor_decoy(), i2c_serial_bus(REAL)].concat()
}

#[test]
fn the_walk_steps_over_a_long_vendor_descriptor() {
    assert_eq!(address(&wrap(&[0x0B, 0x40, 0x01], &decoy_then_real())), REAL);
}

#[test]
fn every_buffer_size_encoding_is_skipped() {
    for size in [&[0x00][..], &[0x0A, 0x80], &[0x0C, 0x40, 0x01, 0, 0]] {
        assert_eq!(address(&wrap(size, &decoy_then_real())), REAL, "{size:x?}");
    }
}

#[test]
fn a_buffer_behind_return_is_unwrapped() {
    let crs = [[0xA4u8].as_slice(), &wrap(&[0x0B, 0x40, 0x01], &decoy_then_real())].concat();
    assert_eq!(address(&crs), REAL);
}

#[test]
fn a_small_descriptor_is_stepped_by_its_own_length() {
    // An I/O port descriptor (0x47, seven bytes) whose fourth byte reads as
    // an EndTag to a walk that misjudges its length.
    let io = [0x47u8, 1, 0, 0, 0x79, 0, 1, 8];
    let desc = [io.as_slice(), &decoy_then_real()].concat();
    assert_eq!(address(&wrap(&[0x0B, 0x48, 0x01], &desc)), REAL);
}

#[test]
fn a_descriptor_past_the_end_tag_is_left_to_the_byte_scan() {
    let desc = [vendor_decoy(), alloc::vec![0x79, 0], i2c_serial_bus(0x33)].concat();
    assert_eq!(address(&wrap(&[0x0B, 0x50, 0x01], &desc)), DECOY);
}

#[test]
fn a_template_past_the_descriptor_cap_is_not_read() {
    let desc = [alloc::vec![0x20u8; 5000], i2c_serial_bus(REAL)].concat();
    assert_eq!(address(&wrap(&[0x0B, 0xA0, 0x13], &desc)), 0);
}

#[test]
fn the_byte_scan_tries_every_offset() {
    let bare = [[0x20u8].as_slice(), &i2c_serial_bus(REAL), &[0x79, 0]].concat();
    assert_eq!(address(&bare), REAL);
}

#[test]
fn the_byte_scan_reads_a_two_byte_length() {
    let mut data = i2c_serial_bus(REAL)[3..].to_vec();
    data.resize(256, 0);
    assert_eq!(address(&large(0x8E, &data)), REAL);
}
