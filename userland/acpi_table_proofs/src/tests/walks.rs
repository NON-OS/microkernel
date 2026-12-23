// NONOS Operating System (AGPL-3.0-or-later)
//! The bounds of the structure walks: MADT, SRAT, HMAT and MCFG each stop
//! at their cap, an HMAT structure shorter than its own header ends the
//! walk, its type is the whole u16, SLIT takes its largest locality count,
//! and HPET is read only as far as its declared length.

use alloc::vec::Vec;

use super::build::{le16, le32, le64, table};
use crate::arch::x86_64::acpi::parser::madt::walk::{structures as madt, MAX_STRUCTURES};
use crate::arch::x86_64::acpi::parser::other::hmat_entry::{self, structures as hmat};
use crate::arch::x86_64::acpi::parser::other::hpet_decode::hpet_base;
use crate::arch::x86_64::acpi::parser::other::mcfg_decode::windows;
use crate::arch::x86_64::acpi::parser::other::slit_matrix::{matrix, LOCAL, MAX_LOCALITIES};
use crate::arch::x86_64::acpi::parser::other::srat_entry::{entries, MAX_ENTRIES};

/// An HMAT Memory Proximity Domain Attributes structure of type `kind`.
fn attribute(kind: u16, memory: u32) -> Vec<u8> {
    [&le16(kind)[..], &[0, 0], &le32(40), &le16(1), &[0, 0], &le32(1), &le32(memory), &[0; 20]]
        .concat()
}

fn hmat_of(structs: &[Vec<u8>]) -> hmat_entry::Hmat {
    hmat(&table(b"HMAT", &[&[0u8; 4][..], &structs.concat()].concat()))
}

#[test]
fn madt_stops_at_its_structure_cap() {
    let body = [&[0u8; 8][..], &[0, 2].repeat(MAX_STRUCTURES + 1)].concat();
    assert_eq!(madt(&table(b"APIC", &body)).count(), MAX_STRUCTURES);
}

#[test]
fn srat_stops_at_its_entry_cap() {
    let mut e = [0u8; 40];
    (e[0], e[1], e[28]) = (1, 40, 1);
    e[16..24].copy_from_slice(&le64(0x1000));
    let body = [&[0u8; 12][..], &e.repeat(MAX_ENTRIES + 1)].concat();
    assert_eq!(entries(&table(b"SRAT", &body)).len(), MAX_ENTRIES);
}

#[test]
fn hmat_stops_at_its_structure_cap() {
    let all = alloc::vec![attribute(0, 3); hmat_entry::MAX_STRUCTURES + 1];
    assert_eq!(hmat_of(&all).attributes.len(), hmat_entry::MAX_STRUCTURES);
}

#[test]
fn an_hmat_structure_shorter_than_its_header_ends_the_walk() {
    // Read four bytes on, the short one's length and the next word would
    // be an unknown structure of eight bytes, then a valid attribute.
    let short = [0u8, 0, 0, 0, 4, 0, 0, 0, 8, 0, 0, 0].to_vec();
    assert!(hmat_of(&[short, attribute(0, 3)]).attributes.is_empty());
}

#[test]
fn an_hmat_type_is_read_as_a_whole_u16() {
    assert!(hmat_of(&[attribute(0x100, 3)]).attributes.is_empty());
}

#[test]
fn slit_takes_its_largest_locality_count() {
    let n = MAX_LOCALITIES;
    let m: Vec<u8> = (0..n * n).map(|i| if i / n == i % n { LOCAL } else { 20 }).collect();
    let t = table(b"SLIT", &[&le64(n as u64)[..], &m].concat());
    assert_eq!(matrix(&t).map(|(count, _)| count), Some(n));
}

#[test]
fn mcfg_keeps_two_hundred_and_fifty_six_windows() {
    let w = [&le64(0xE000_0000)[..], &[0, 0, 0, 0xFF, 0, 0, 0, 0]].concat();
    let body = [&[0u8; 8][..], &w.repeat(257)].concat();
    assert_eq!(windows(&table(b"MCFG", &body)).len(), 256);
}

#[test]
fn hpet_is_read_only_as_far_as_its_declared_length() {
    let mut t = table(b"HPET", &[[0u8; 8].as_slice(), &le64(0xFED0_0000), &[0; 4]].concat());
    assert_eq!(hpet_base(&t), Some(0xFED0_0000));
    t[4..8].copy_from_slice(&le32(52));
    assert_eq!(hpet_base(&t), None);
}
