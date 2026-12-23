// NONOS Operating System (AGPL-3.0-or-later)
//! FADT decoding: length bounded, X_ fields preferred, checksum advisory.

use crate::arch::x86_64::acpi::hw::fadt_decode::*;
use crate::arch::x86_64::acpi::hw::gas::*;
use crate::fadt_fixture::{gemini_lake_fadt, FadtBuilder};

#[test]
fn a_gemini_lake_fadt_decodes_to_its_registers() {
    let f = decode_fadt(&gemini_lake_fadt()).expect("FACP");
    assert!(f.checksum_ok);
    assert_eq!(f.dsdt, 0x7AB3_6000);
    assert_eq!(f.sci_int, 9);
    assert_eq!(f.pm1a_cnt.address, 0x404);
    assert_eq!(f.pm1a_cnt.bit_width, 16);
    assert!(!f.pm1b_cnt.is_present());
    assert_eq!(f.pm_tmr.address, 0x408);
    assert_eq!(f.gpe0.address, 0x420);
    assert_eq!(f.gpe0_len, 0x20);
    assert!(f.has_reset_reg());
    assert_eq!(f.reset_reg.address, 0xCF9);
    assert_eq!(f.reset_value, 6);
    assert!(!f.is_hw_reduced());
    assert!(f.has_8042());
}

#[test]
fn a_short_acpi1_fadt_never_reads_past_its_length() {
    // 116 bytes declared; the slice carries garbage after it that looks like
    // a reset register and X_ blocks.
    let mut t = FadtBuilder::new(116)
        .u32(off::PM1A_CNT_BLK, 0xB004)
        .u8(off::PM1_CNT_LEN, 2)
        .u32(off::FLAGS, FLAG_RESET_REG_SUP)
        .sealed();
    t.resize(276, 0xEE);
    let f = decode_fadt(&t).unwrap();
    assert!(f.checksum_ok, "checksum covers only the declared length");
    assert_eq!(f.pm1a_cnt, Gas::io(0xB004, 2));
    assert!(!f.reset_reg.is_present());
    assert!(!f.has_reset_reg());
    assert_eq!(f.sleep_control, Gas::empty());
    assert_eq!(f.dsdt, 0);
}

#[test]
fn x_blocks_win_over_legacy_ports_when_nonzero() {
    let t = FadtBuilder::new(244)
        .u32(off::DSDT, 0x1000)
        .u64(off::X_DSDT, 0x1_2345_6000)
        .u32(off::FIRMWARE_CTRL, 0x2000)
        .u64(off::X_FIRMWARE_CTRL, 0x1_0000_0000)
        .u32(off::PM1A_CNT_BLK, 0x604)
        .u8(off::PM1_CNT_LEN, 2)
        .gas(
            off::X_PM1A_CNT_BLK,
            Gas { space: 0, bit_width: 16, bit_offset: 0, access_size: 2, address: 0xFED8_0804 },
        )
        .sealed();
    let f = decode_fadt(&t).unwrap();
    assert_eq!(f.dsdt, 0x1_2345_6000);
    assert_eq!(f.firmware_ctrl, 0x1_0000_0000);
    assert_eq!(f.pm1a_cnt.space, SPACE_SYSTEM_MEMORY);
    assert_eq!(f.pm1a_cnt.address, 0xFED8_0804);
}

#[test]
fn legacy_ports_are_used_when_x_blocks_are_zero() {
    let t = FadtBuilder::new(244)
        .u32(off::DSDT, 0x1000)
        .u32(off::PM1A_EVT_BLK, 0x600)
        .u32(off::PM1B_CNT_BLK, 0x2004)
        .u32(off::PM1A_CNT_BLK, 0x604)
        .u8(off::PM1_EVT_LEN, 4)
        .u8(off::PM1_CNT_LEN, 2)
        .sealed();
    let f = decode_fadt(&t).unwrap();
    assert_eq!(f.dsdt, 0x1000);
    assert_eq!(f.pm1a_evt, Gas::io(0x600, 4));
    assert_eq!(f.pm1a_cnt, Gas::io(0x604, 2));
    assert_eq!(f.pm1b_cnt, Gas::io(0x2004, 2));
}
