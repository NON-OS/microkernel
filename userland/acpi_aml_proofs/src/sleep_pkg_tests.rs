// NONOS Operating System (AGPL-3.0-or-later)
//! The edges of reading `\_Sx`: every integer width, a two-byte PkgLength,
//! a package whose declared length ends before its elements or after its
//! block, an empty package, the 3-bit mask, no state past `\_S5`, and the
//! Method form only when its PkgLength reaches the name and it returns.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::aml::sleep_obj::{find_sleep_package, SleepPackage};

/// `Name (_S5_, Package)` with the PkgLength given as `len`, bytes and all.
fn named(len: &[u8], count: u8, elems: &[u8]) -> Vec<u8> {
    [&[0x08u8][..], b"_S5_", &[0x12], len, &[count], elems].concat()
}

/// The same with the PkgLength that fits the elements exactly.
fn exact(count: u8, elems: &[u8]) -> Vec<u8> {
    named(&[(2 + elems.len()) as u8], count, elems)
}

fn s5(aml: &[u8]) -> Option<(u8, u8)> {
    find_sleep_package(aml, 5).map(|SleepPackage { slp_typ_a, slp_typ_b }| (slp_typ_a, slp_typ_b))
}

#[test]
fn ones_dword_and_qword_constants_are_read() {
    assert_eq!(s5(&exact(2, &[0xFF, 0xFF])), Some((7, 7)));
    assert_eq!(s5(&exact(2, &[0x0C, 5, 0, 0, 0, 0x0C, 3, 0, 0, 0])), Some((5, 3)));
    assert_eq!(s5(&exact(2, &[0x0E, 5, 0, 0, 0, 0, 0, 0, 0, 0x01])), Some((5, 1)));
}

#[test]
fn only_the_low_three_bits_are_kept() {
    assert_eq!(s5(&exact(2, &[0x0A, 0x0F, 0x0A, 0x0F])), Some((7, 7)));
}

#[test]
fn a_two_byte_package_length_is_read() {
    // Count, two elements and nine Zero pads after a two-byte PkgLength: 16.
    let elems = [&[0x0A, 7, 0x0A, 7][..], &[0; 9]].concat();
    assert_eq!(s5(&named(&[0x40, 0x01], 4, &elems)), Some((7, 7)));
}

#[test]
fn a_declared_length_is_held_to_its_elements_and_its_block() {
    // One past the block.
    assert_eq!(s5(&named(&[7], 2, &[0x0A, 7, 0x0A, 7])), None);
    // Ends inside the first element, then inside the second.
    assert_eq!(s5(&named(&[3], 1, &[0x0A, 7, 0, 0])), None);
    assert_eq!(s5(&named(&[5], 2, &[0x0A, 7, 0x0A, 7, 0])), None);
}

#[test]
fn an_empty_package_gives_no_answer() {
    assert_eq!(s5(&exact(0, &[0x0A, 7])), None);
}

#[test]
fn there_is_no_state_past_s5() {
    let mut aml = exact(2, &[0x01, 0x01]);
    aml[3] = b'6';
    assert_eq!(find_sleep_package(&aml, 6), None);
}

#[test]
fn a_method_with_a_two_byte_length_is_read() {
    let aml = [&[0x14u8, 0x40, 0x01][..], b"_S5_", &[0x00, 0xA4, 0x12, 0x04, 0x02, 0x01, 0x01]];
    assert_eq!(s5(&aml.concat()), Some((1, 1)));
}

#[test]
fn a_method_form_needs_its_length_to_reach_the_name_and_a_return() {
    // 0x14 three bytes before the name, but its PkgLength is one byte long.
    let off = [&[0x14u8, 0x05, 0x07][..], b"_S5_", &[0x00, 0xA4, 0x12, 0x04, 0x02, 0x01, 0x01]];
    assert_eq!(s5(&off.concat()), None);
    // A Store, not a Return, ahead of the package.
    let store = [&[0x14u8, 0x0B][..], b"_S5_", &[0x00, 0x70, 0x12, 0x04, 0x02, 0x01, 0x01]];
    assert_eq!(s5(&store.concat()), None);
}
