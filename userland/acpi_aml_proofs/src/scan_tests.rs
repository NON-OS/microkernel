// NONOS Operating System (AGPL-3.0-or-later)
//! Proofs for the AML device scan: an I2C controller is found by its own
//! `_HID` with its MMIO and interrupt, a touchpad `_HID` is never mistaken for
//! a controller, the scan is panic-free on arbitrary bytes, a damaged device
//! still gives a `_HID` of one shape and a `_CRS` inside its body, and a
//! NameString or PkgLength ends exactly where its bytes do.

use crate::arch::x86_64::acpi::aml::controller::{
    find_i2c_controller_devices, parse_controller_crs,
};
use crate::arch::x86_64::acpi::aml::types::LpssController;
use crate::fixtures::{crs_buffer, device, ext_interrupt, i2c_serial_bus, memory32_fixed};

use alloc::vec::Vec;

// EISAID compressions of the identifiers used below.
const INT33C3: [u8; 4] = [0x25, 0xD4, 0x33, 0xC3];
const PNP0C50: [u8; 4] = [0x41, 0xD0, 0x0C, 0x50];

fn controller_crs() -> Vec<u8> {
    let mut desc = memory32_fixed(0xFE10_2000, 0x1000);
    desc.extend_from_slice(&ext_interrupt(27));
    crs_buffer(&desc)
}

#[test]
fn a_controller_device_is_found_with_its_mmio_and_irq() {
    let dev = device(b"I2C1", INT33C3, &controller_crs());
    let found = find_i2c_controller_devices(&dev);
    assert_eq!(found.len(), 1);
    assert_eq!(&found[0].hid[..7], b"INT33C3");

    let mut ctl = LpssController::new(found[0].hid);
    parse_controller_crs(found[0].crs.unwrap(), &mut ctl);
    assert_eq!(ctl.mmio_base, 0xFE10_2000);
    assert_eq!(ctl.irq, 27);
}

#[test]
fn a_touchpad_is_not_mistaken_for_a_controller() {
    let dev = device(b"TPD0", PNP0C50, &crs_buffer(&i2c_serial_bus(0x15)));
    assert!(find_i2c_controller_devices(&dev).is_empty());
}

#[test]
fn scanning_never_panics_on_hostile_bytes() {
    fn xs(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }
    for seed in 1..100_000u64 {
        let mut s = seed;
        let len = (xs(&mut s) % 96) as usize;
        let raw: Vec<u8> = (0..len).map(|_| (xs(&mut s) & 0xff) as u8).collect();
        let _ = find_i2c_controller_devices(&raw);
    }
}

#[test]
fn a_name_string_ends_exactly_where_its_segments_do() {
    use crate::arch::x86_64::acpi::aml::scan::skip_name_string;
    assert_eq!(skip_name_string(b"_SB_", 0), Some(4));
    assert_eq!(skip_name_string(b"_SB", 0), None, "a NameSeg one byte short");
    assert_eq!(
        skip_name_string(b"\x2E_SB_PCI0", 0),
        Some(9),
        "a DualNamePrefix holds two segments"
    );
    assert_eq!(skip_name_string(b"\x2E_SB_PCI", 0), None, "a second segment cut short");
    assert_eq!(skip_name_string(b"\\\0", 0), Some(2), "a root prefix then a NullName");
    assert_eq!(skip_name_string(b"^^_SB_", 0), Some(6), "parent prefixes then one segment");
}

#[test]
fn a_pkg_length_reads_each_following_byte_above_the_lead_nibble() {
    use crate::arch::x86_64::acpi::aml::scan::read_pkg_length;
    assert_eq!(read_pkg_length(&[0x3F], 0), Some((0x3F, 1)));
    assert_eq!(read_pkg_length(&[0x45, 0x12], 0), Some((0x125, 2)));
    assert_eq!(read_pkg_length(&[0x85, 0x12, 0x34], 0), Some((0x34125, 3)));
    assert_eq!(read_pkg_length(&[0x85, 0x12], 0), None, "a following byte missing");
}

#[test]
fn a_damaged_device_keeps_its_hid_shape_and_its_crs_inside_it() {
    use crate::arch::x86_64::acpi::aml::device_scopes;
    let inside = |inner: &[u8], outer: &[u8]| {
        let (i, o) = (inner.as_ptr() as usize, outer.as_ptr() as usize);
        i >= o && i + inner.len() <= o + outer.len()
    };
    let good = device(b"TPD0", PNP0C50, &crs_buffer(&i2c_serial_bus(0x15)));
    assert_eq!(&device_scopes(&good)[0].hid, b"PNP0C50\0");
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..20_000 {
        let mut raw = good.clone();
        for _ in 0..3 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let at = (x >> 8) as usize % raw.len();
            raw[at] = [0x0D, 0x0C, 0x0A, 0x0B, 0x00, 0x5B, 0x82, x as u8][(x >> 40) as usize % 8];
        }
        for s in device_scopes(&raw) {
            let n = s.hid.iter().position(|c| *c == 0).unwrap_or(8);
            assert!(n > 0 && s.hid[n..].iter().all(|c| *c == 0), "{:?}", s.hid);
            assert!(inside(s.body, &raw));
            assert!(s.crs.is_none_or(|c| inside(c, s.body)));
        }
    }
}
