// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)

//! The extension section's walk, as `rtlbt_parse_firmware` walks it, on
//! files built here: instructions read back from the signature, each an
//! opcode, a length and that many octets. Opcode 0 of length 1 is the
//! project; any other is stepped over by its length and three; 0xff
//! ends the walk, an empty instruction ends it as no project, and the
//! walk never reads into the 14-octet header or the three after it.

use nonos_bt_rtl::project::{project, EXTENSION_SIG};
use nonos_bt_rtl::RtlError;

/// 17 octets of header, then `instrs` (opcode, length, data octet), the
/// first read first, each laid out as btrtl.c steps over it: `length`
/// octets, the data octet, the length, the opcode; then the signature.
fn file(head: [u8; 17], instrs: &[(u8, u8, u8)]) -> Vec<u8> {
    let mut f = head.to_vec();
    for &(op, len, data) in instrs.iter().rev() {
        f.extend(core::iter::repeat_n(0xee, usize::from(len)));
        f.extend([data, len, op]);
    }
    f.extend_from_slice(&EXTENSION_SIG);
    f
}

fn walk(instrs: &[(u8, u8, u8)]) -> Result<u8, RtlError> {
    project(&file([0; 17], instrs))
}

#[test]
fn the_project_is_opcode_zero_of_one_octet() {
    assert_eq!(walk(&[(0, 1, 10)]), Ok(10));
    assert_eq!(walk(&[(0, 2, 7), (0, 1, 10)]), Ok(10), "two octets are not it");
    assert_eq!(walk(&[(3, 1, 9), (0, 1, 10)]), Ok(10), "opcode 3 is not it");
    assert_eq!(walk(&[(3, 5, 9), (0, 1, 10)]), Ok(10), "stepped by length and three");
}

#[test]
fn the_end_opcode_and_an_empty_instruction_end_the_walk() {
    assert_eq!(walk(&[(0xff, 1, 1), (0, 1, 10)]), Err(RtlError::NoProject));
    assert_eq!(walk(&[(5, 0, 9), (0, 1, 10)]), Err(RtlError::NoProject));
}

#[test]
fn the_walk_stops_above_the_header() {
    // The last instruction, in octets 14 to 16, steps to octet 13, below
    // the walk's floor; there the header holds what reads as a project.
    let mut head = [0u8; 17];
    head[10..13].copy_from_slice(&[10, 1, 0]);
    head[14..17].copy_from_slice(&[9, 1, 6]);
    assert_eq!(project(&file(head, &[])), Err(RtlError::NoProject));
}
