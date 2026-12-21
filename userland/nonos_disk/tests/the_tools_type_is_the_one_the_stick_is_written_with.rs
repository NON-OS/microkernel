// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tools partition type here is, byte for byte, the one the image
//! build writes into the table of a stick (`tools/nonos_toolchain`), so
//! the region an installer copies is the region the kernel finds.

use nonos_disk::Guid;

const PACKER: &str = include_str!("../../../tools/nonos_toolchain/src/stick.rs");
const FIELD: &str = "pub const TOOLS_TYPE: [u8; 16] = [";

fn written() -> Vec<u8> {
    let at = PACKER.find(FIELD).expect("the packer names TOOLS_TYPE") + FIELD.len();
    let end = PACKER[at..].find("];").expect("the array ends") + at;
    PACKER[at..end]
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| u8::from_str_radix(t.trim_start_matches("0x"), 16).expect("a hex byte"))
        .collect()
}

#[test]
fn tools_type_is_the_bytes_the_stick_table_is_written_with() {
    assert_eq!(written(), Guid::NONOS_TOOLS.0);
}

#[test]
fn tools_type_reads_as_the_guid_the_adr_names() {
    assert_eq!(&Guid::NONOS_TOOLS.text(), b"D2F862A1-C9EF-4427-B765-B5ABDB9E9002");
}
