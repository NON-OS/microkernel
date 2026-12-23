// NONOS Operating System (AGPL-3.0-or-later)
//! The WDAT watchdog header, each field read at its offset: the PCI
//! address, the period and the two counts, the enabled and stopped-in-sleep
//! flags; the instruction list cut at its cap; and each instruction's kind,
//! preserve bit and register, with a bit offset of 64 refused.

use alloc::vec::Vec;

use super::build::{le16, le32, le64, table};
use crate::arch::x86_64::acpi::parser::other::wdat_decode::{Kind, Reg};
use crate::arch::x86_64::acpi::parser::other::wdat_entry::{wdat, MAX_ENTRIES};

/// The watchdog header after the SDT header, with `count` instructions of
/// kind 2 in I/O space following it.
fn watchdog(flags: u8, count: u32) -> Vec<u8> {
    let mut body = [0u8; 32];
    body[4..6].copy_from_slice(&le16(1));
    (body[6], body[7], body[8]) = (2, 3, 4);
    body[12..16].copy_from_slice(&le32(100));
    body[16..20].copy_from_slice(&le32(200));
    body[20..24].copy_from_slice(&le32(50));
    body[24] = flags;
    body[28..32].copy_from_slice(&le32(count));
    let mut e = [0u8; 24];
    (e[0], e[1], e[4]) = (1, 2, 1);
    e[8..16].copy_from_slice(&le64(0x400));
    let body = [&body[..], &e.repeat(count as usize)].concat();
    table(b"WDAT", &body)
}

#[test]
fn each_header_field_is_read_at_its_offset() {
    let w = wdat(&watchdog(0x81, 1)).expect("a table with its header");
    assert_eq!(w.pci, (1, 2, 3, 4));
    assert_eq!((w.period_ms, w.max_count, w.min_count), (100, 200, 50));
    assert!(w.enabled && w.stopped_in_sleep);
}

#[test]
fn the_instruction_list_stops_at_its_cap() {
    let w = wdat(&watchdog(1, 129)).expect("a table with its header");
    assert_eq!((w.entries.len(), MAX_ENTRIES), (128, 128));
}

/// A WDAT with one instruction of each given (flags, bit offset).
fn with_instructions(list: &[(u8, u8)]) -> Vec<u8> {
    let mut body = [0u8; 32];
    body[28..32].copy_from_slice(&le32(list.len() as u32));
    let mut body = body.to_vec();
    for &(flags, bit_offset) in list {
        let mut e = [0u8; 24];
        (e[0], e[1], e[4], e[5], e[6], e[7]) = (5, flags, 1, 16, bit_offset, 2);
        e[8..16].copy_from_slice(&le64(0x400));
        body.extend_from_slice(&e);
    }
    table(b"WDAT", &body)
}

#[test]
fn each_instruction_kind_preserve_bit_and_register_is_read() {
    let w = wdat(&with_instructions(&[(0, 3), (1, 3), (2, 3), (0x83, 3)])).expect("header");
    let kinds: Vec<_> = w.entries.iter().map(|i| (i.kind, i.preserve)).collect();
    let want = [
        (Kind::ReadValue, false),
        (Kind::ReadCountdown, false),
        (Kind::WriteValue, false),
        (Kind::WriteCountdown, true),
    ];
    assert_eq!(kinds, want);
    let reg = Reg { space: 1, bit_width: 16, bit_offset: 3, access_size: 2, address: 0x400 };
    assert!(w.entries.iter().all(|i| i.reg == reg && i.action == 5));
}

#[test]
fn a_bit_offset_of_sixty_four_is_malformed() {
    let w = wdat(&with_instructions(&[(2, 63), (2, 64)])).expect("header");
    assert_eq!((w.entries.len(), w.malformed), (1, 1));
}
