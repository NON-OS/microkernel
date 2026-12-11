// NONOS Operating System (AGPL-3.0-or-later)
//! Segment rules: no write with execute, no overlap though adjacency is
//! allowed, and the target taken from p_paddr when set.

use super::*;

#[test]
fn refuses_write_and_execute() {
    let b = elf(
        3,
        183,
        TEXT,
        &[(PT_LOAD, R | W | X, 0x1000, TEXT, 0, 0x100, 0x100)],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::WriteExecute));
}

#[test]
fn refuses_overlapping_segments() {
    let b = elf(
        3,
        183,
        TEXT,
        &[
            (PT_LOAD, R | X, 0x1000, TEXT, 0, 0x100, 0x100),
            (PT_LOAD, R | W, 0x1000, TEXT + 0xff, 0, 0x10, 0x10),
        ],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::Overlap));
}

#[test]
fn adjacent_segments_are_not_an_overlap() {
    let b = elf(
        3,
        183,
        TEXT,
        &[
            (PT_LOAD, R | X, 0x1000, TEXT, 0, 0x100, 0x100),
            (PT_LOAD, R | W, 0x1000, TEXT + 0x100, 0, 0x10, 0x10),
        ],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert!(read(&b).is_ok());
}

#[test]
fn the_target_is_paddr_when_set() {
    let b = elf(
        3,
        183,
        TEXT,
        &[(PT_LOAD, R | X, 0x1000, 0xdead_0000, TEXT, 0x100, 0x100)],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b).unwrap().virt_min, TEXT);
}
