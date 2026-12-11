// NONOS Operating System (AGPL-3.0-or-later)
//! The entry point keeps its offset from the lowest segment once placed.

use super::*;

#[test]
fn the_entry_keeps_its_offset_from_the_lowest_segment() {
    // Entry 0x800 into the text, the header there.
    let b = elf(
        3,
        183,
        TEXT + 0x800,
        &[(PT_LOAD, R | X, 0x1000, TEXT, 0, 0x1000, 0x1000)],
        0x1800,
        Some(0x2000),
        0x2000,
    );
    let l = read(&b).unwrap();
    assert_eq!(l.footprint, 0x2000);
    let p = place(&l, TOP, RAM, RAM_END, &[]).unwrap();
    assert_eq!(p.entry, p.load + 0x800);
}
