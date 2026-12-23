// NONOS Operating System (AGPL-3.0-or-later)
//! The WDAT watchdog header, each field read at its offset: the PCI
//! address, the period and the two counts, the enabled and stopped-in-sleep
//! flags; and the instruction list cut at its cap.

use alloc::vec::Vec;

use super::build::{le16, le32, le64, table};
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
