// NONOS Operating System (AGPL-3.0-or-later)
//! ELF header rules: the good kernel layout and footprint, and refusal of
//! non-ELF files, other machines, ET_EXEC, high links and other file types.

use super::*;

#[test]
fn reads_the_good_kernel() {
    let l = layout();
    assert_eq!(l.count, 2);
    assert_eq!(l.virt_min, TEXT);
    assert_eq!(l.entry, TEXT);
    // The image_size of the header, larger than the span 0x2100.
    assert_eq!(l.footprint, 0x6100);
}

#[test]
fn the_span_wins_when_the_header_claims_less() {
    let mut b = good();
    b[0x1000 + 16..0x1000 + 24].copy_from_slice(&0x10u64.to_le_bytes());
    assert_eq!(read(&b).unwrap().footprint, 0x2100);
}

#[test]
fn refuses_what_is_not_an_elf() {
    for at in [0usize, 4, 5] {
        let mut b = good();
        b[at] ^= 0xff;
        assert_eq!(read(&b), Err(Unplaceable::NotElf), "byte {at}");
    }
    assert_eq!(read(&good()[..63]), Err(Unplaceable::NotElf));
}

#[test]
fn refuses_another_machine() {
    let mut b = good();
    b[18..20].copy_from_slice(&62u16.to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::NotAarch64));
}

#[test]
fn refuses_an_et_exec_as_the_loader_does() {
    let mut b = good();
    b[16..18].copy_from_slice(&2u16.to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::Route));
}

#[test]
fn refuses_an_image_linked_high() {
    let hi = 0xFFFF_8000_0008_0000u64;
    let b = elf(
        3,
        183,
        hi,
        &[(PT_LOAD, R | X, 0x1000, hi, 0, 0x100, 0x100)],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::Route));
}

#[test]
fn refuses_a_relocatable_or_core_file() {
    for t in [0u16, 1, 4] {
        let mut b = good();
        b[16..18].copy_from_slice(&t.to_le_bytes());
        assert_eq!(read(&b), Err(Unplaceable::Route), "e_type {t}");
    }
}
