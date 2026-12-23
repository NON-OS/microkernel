// NONOS Operating System (AGPL-3.0-or-later)
//! FADT fields the decoder pins or reports: PM1 widths held to their fixed
//! sizes, a bad checksum reported but not fatal, the sleep registers of a
//! hardware-reduced FADT, and a table that is not a FADT refused.

use crate::arch::x86_64::acpi::hw::fadt_decode::*;
use crate::arch::x86_64::acpi::hw::gas::*;
use crate::fadt_fixture::{gemini_lake_fadt, FadtBuilder};

#[test]
fn wrong_pm1_widths_are_pinned_to_the_fixed_sizes() {
    let t = FadtBuilder::new(244)
        .gas(
            off::X_PM1A_CNT_BLK,
            Gas { space: 1, bit_width: 32, bit_offset: 0, access_size: 3, address: 0x1804 },
        )
        .gas(
            off::X_PM1A_EVT_BLK,
            Gas { space: 1, bit_width: 8, bit_offset: 0, access_size: 1, address: 0x1800 },
        )
        .sealed();
    let f = decode_fadt(&t).unwrap();
    assert_eq!(f.pm1a_cnt.bit_width, 16);
    assert_eq!(f.pm1a_evt.bit_width, 32);
}

#[test]
fn a_bad_checksum_is_reported_not_fatal() {
    let mut t = gemini_lake_fadt();
    t[9] = t[9].wrapping_add(1);
    let f = decode_fadt(&t).unwrap();
    assert!(!f.checksum_ok);
    assert_eq!(f.pm1a_cnt.address, 0x404);
}

#[test]
fn hardware_reduced_fadts_carry_the_sleep_registers() {
    let t = FadtBuilder::new(276)
        .u32(off::FLAGS, FLAG_HW_REDUCED_ACPI)
        .gas(off::SLEEP_CONTROL_REG, Gas::io(0x1008, 1))
        .gas(off::SLEEP_STATUS_REG, Gas::io(0x100C, 1))
        .sealed();
    let f = decode_fadt(&t).unwrap();
    assert!(f.is_hw_reduced());
    assert_eq!(f.sleep_control.address, 0x1008);
}

#[test]
fn something_that_is_not_a_fadt_is_refused() {
    assert!(decode_fadt(b"APIC\x2c\0\0\0").is_none());
    assert!(decode_fadt(&[0u8; 10]).is_none());
    let mut t = FadtBuilder::new(116).sealed();
    t[4..8].copy_from_slice(&8u32.to_le_bytes());
    assert!(decode_fadt(&t).is_none(), "a length below the header is not a table");
}
