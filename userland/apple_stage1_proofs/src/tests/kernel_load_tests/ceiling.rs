// NONOS Operating System (AGPL-3.0-or-later)
//! Load refusals: a span or header past `MAX_KERNEL_SIZE`, a segment end that
//! overflows, an entry outside file bytes, and no image header.

use super::*;

#[test]
fn refuses_a_span_past_the_loaders_ceiling() {
    let b = elf(
        3,
        183,
        TEXT,
        &[
            (PT_LOAD, R | X, 0x1000, TEXT, 0, 0x100, 0x100),
            (PT_LOAD, R | W, 0x1000, TEXT + MAX_KERNEL_SIZE, 0, 0, 1),
        ],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::Size));
}

#[test]
fn refuses_a_header_claiming_past_the_ceiling() {
    let mut b = good();
    b[0x1000 + 16..0x1000 + 24].copy_from_slice(&(MAX_KERNEL_SIZE + 1).to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::Size));
}

#[test]
fn refuses_a_segment_end_that_overflows() {
    let b = elf(
        3,
        183,
        TEXT,
        &[(PT_LOAD, R | X, 0x1000, u64::MAX - 0x10, 0, 0x100, 0x100)],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::Size));
}

#[test]
fn refuses_an_entry_outside_file_bytes() {
    let mut b = good();
    // In the BSS of the data segment, past its file bytes.
    b[24..32].copy_from_slice(&(DATA + 0x200).to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::Entry));
    let mut b = good();
    b[24..32].copy_from_slice(&0x10u64.to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::Entry));
}

#[test]
fn refuses_no_image_header_as_the_loader_does() {
    let b = elf(
        3,
        183,
        TEXT,
        &[
            (PT_LOAD, R | X, 0x1000, TEXT, 0, 0x100, 0x100),
            (PT_LOAD, R | W, 0x2000, DATA, 0, 0x100, 0x1100),
        ],
        0x1000,
        None,
        0x2100,
    );
    assert_eq!(read(&b), Err(Unplaceable::NoHeader));
    let mut b = good();
    b[0x1000 + 16..0x1000 + 24].copy_from_slice(&0u64.to_le_bytes());
    assert_eq!(read(&b), Err(Unplaceable::NoHeader));
}
