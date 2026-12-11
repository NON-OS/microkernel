// NONOS Operating System (AGPL-3.0-or-later)
//! Program header rules: the table inside the image, one to 32 loads, memsz
//! not below filesz, and file bytes inside the image.

use super::*;

#[test]
fn refuses_a_program_header_table_outside_the_image() {
    let mut b = good();
    let near_end = b.len() as u64 - 60;
    b[32..40].copy_from_slice(&near_end.to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::Headers));
    let mut b = good();
    b[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::Headers));
    let mut b = good();
    b[54..56].copy_from_slice(&64u16.to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::Headers));
}

#[test]
fn refuses_no_loads_and_too_many() {
    let b = elf(3, 183, TEXT, &[(2, R, 0, 0, 0, 0, 0)], 0x1000, Some(0x1000), 0x2000);
    assert_eq!(read(&b), Err(Unplaceable::Loads));
    let phs: Vec<Ph> =
        (0..33).map(|i| (PT_LOAD, R, 0x1000, TEXT + 0x100 * i, 0, 0x10, 0x10)).collect();
    let b = elf(3, 183, TEXT, &phs, 0x1000, Some(0x10_0000), 0x3000);
    assert_eq!(read(&b), Err(Unplaceable::Loads));
}

#[test]
fn takes_exactly_the_loaders_table_of_loads() {
    let phs: Vec<Ph> =
        (0..32).map(|i| (PT_LOAD, R, 0x1000, TEXT + 0x100 * i, 0, 0x100, 0x100)).collect();
    let b = elf(3, 183, TEXT, &phs, 0x1000, Some(0x10_0000), 0x3000);
    assert_eq!(read(&b).unwrap().count, 32);
}

#[test]
fn refuses_memsz_below_filesz() {
    let b = elf(
        3,
        183,
        TEXT,
        &[(PT_LOAD, R | X, 0x1000, TEXT, 0, 0x100, 0xff)],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::Segment));
}

#[test]
fn refuses_file_bytes_past_the_image() {
    let b = elf(
        3,
        183,
        TEXT,
        &[(PT_LOAD, R | X, 0x1000, TEXT, 0, 0x101, 0x101)],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::Segment));
    let b = elf(
        3,
        183,
        TEXT,
        &[(PT_LOAD, R | X, u64::MAX, TEXT, 0, 2, 2)],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::Segment));
}
