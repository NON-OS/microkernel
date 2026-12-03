// NONOS Operating System (AGPL-3.0-or-later)
//! The stage's checks before it writes its own relocations: a load address
//! off a 16 KiB boundary, a relocation of another type, a place outside the
//! image or off an eight-byte boundary are each refused before anything is
//! written; the value written is the load address plus the addend.

use crate::relocate::*;

const BASE: u64 = 0x100_0000_4000;

fn rel(offset: u64, addend: u64) -> Rela {
    Rela { offset, info: R_AARCH64_RELATIVE, addend }
}

#[test]
fn a_well_formed_table_is_accepted_and_its_values_are_the_load_address_plus_addend() {
    let table = [rel(0x4cf0, 0x1234), rel(0x4cf8, 0)];
    assert_eq!(check(&table, BASE, 0x4ee8), Ok(()));
    assert_eq!(value(&table[0], BASE), BASE + 0x1234);
    assert_eq!(check(&[], BASE, 0), Ok(()), "nothing to relocate");
}

#[test]
fn the_load_address_must_be_page_aligned() {
    let table = [rel(0x10, 0)];
    for off in [0x1000, 0x2000, 0x3ff8, 8] {
        assert_eq!(check(&table, BASE + off, 0x100), Err(Refused::LoadMisaligned), "{off:#x}");
    }
    assert_eq!(check(&table, BASE + 0x4000, 0x100), Ok(()));
}

#[test]
fn each_entry_is_checked_before_any_is_written() {
    let mut other = rel(0x10, 0);
    other.info = 257; // R_AARCH64_ABS64
    assert_eq!(check(&[rel(0x8, 0), other], BASE, 0x100), Err(Refused::NotRelative));
    assert_eq!(check(&[rel(0xf8, 0)], BASE, 0x100), Ok(()), "the last eight bytes");
    assert_eq!(check(&[rel(0xf9, 0)], BASE, 0x100), Err(Refused::OutsideImage));
    assert_eq!(check(&[rel(0x100, 0)], BASE, 0x100), Err(Refused::OutsideImage));
    assert_eq!(check(&[rel(u64::MAX, 0)], BASE, 0x100), Err(Refused::OutsideImage));
    assert_eq!(
        check(&[rel(0, 0)], BASE, 4),
        Err(Refused::OutsideImage),
        "an image shorter than a word"
    );
    assert_eq!(check(&[rel(0x14, 0)], BASE, 0x100), Err(Refused::MisalignedPlace));
}
