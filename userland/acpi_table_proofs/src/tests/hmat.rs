// NONOS Operating System (AGPL-3.0-or-later)
//! HMAT locality matrices field by field: the hierarchy's four bits, the
//! data type up to 5, a 64-bit base unit, targets after the initiators, at
//! most 256 domains on either side, and every entry present; and an
//! attribute structure too short for its domains left out.

use alloc::vec::Vec;

use super::build::{le16, le32, le64, table};
use crate::arch::x86_64::acpi::parser::other::hmat_entry::{structures, Hmat};

fn locality(flags: u8, kind: u8, m: u32, n: u32, entries: usize) -> Vec<u8> {
    let inits: Vec<u8> = (0..m).flat_map(le32).collect();
    let targets: Vec<u8> = (0..n).flat_map(|t| le32(100 + t)).collect();
    let cells: Vec<u8> = (0..entries as u16).flat_map(le16).collect();
    let len = 32 + inits.len() + targets.len() + cells.len();
    let head = [&le16(1)[..], &[0, 0], &le32(len as u32), &[flags, kind, 0, 0]].concat();
    let counts = [&le32(m)[..], &le32(n), &[0; 4], &le64(0x1_0000_0064)].concat();
    [head, counts, inits, targets, cells].concat()
}

fn hmat(structs: &[Vec<u8>]) -> Hmat {
    structures(&table(b"HMAT", &[&[0u8; 4][..], &structs.concat()].concat()))
}

#[test]
fn a_matrix_is_read_field_by_field() {
    let h = hmat(&[locality(0x09, 5, 2, 3, 6)]);
    let x = &h.matrices[0];
    assert_eq!((x.hierarchy, x.data_type, x.base_unit), (9, 5, 0x1_0000_0064));
    assert_eq!(
        (x.initiators.as_slice(), x.targets.as_slice()),
        (&[0, 1][..], &[100, 101, 102][..])
    );
    assert_eq!(x.entries, [0, 1, 2, 3, 4, 5]);
}

#[test]
fn a_data_type_past_five_or_a_missing_entry_gives_no_matrix() {
    assert!(hmat(&[locality(0, 6, 1, 1, 1)]).matrices.is_empty());
    assert!(hmat(&[locality(0, 0, 2, 2, 3)]).matrices.is_empty());
}

#[test]
fn either_side_holds_at_most_two_hundred_and_fifty_six_domains() {
    assert_eq!(hmat(&[locality(0, 0, 256, 1, 256)]).matrices.len(), 1);
    assert!(hmat(&[locality(0, 0, 257, 1, 257)]).matrices.is_empty());
    assert!(hmat(&[locality(0, 0, 1, 257, 257)]).matrices.is_empty());
}

#[test]
fn an_attribute_too_short_for_its_domains_is_left_out() {
    let short = [&le16(0)[..], &[0, 0], &le32(16), &le16(1), &[0, 0], &le32(1)].concat();
    assert!(hmat(&[short]).attributes.is_empty());
}
