// NONOS Operating System (AGPL-3.0-or-later)
//! The ELF types the loader takes: an ET_EXEC is refused, since every image
//! is moved by a random base it was not linked for.

use super::parse_header::validate_elf;
use crate::elf::errors::ElfError;
use crate::elf_image::{header, program};

fn of_type(e_type: u16) -> Result<(), ElfError> {
    let mut bytes = program(0, &[], &[]);
    bytes[16..18].copy_from_slice(&e_type.to_le_bytes());
    validate_elf(&header(&bytes))
}

#[test]
fn an_et_exec_image_is_refused_as_the_wrong_type() {
    assert_eq!(of_type(2), Err(ElfError::InvalidType));
}

#[test]
fn a_static_pie_image_is_taken() {
    assert_eq!(of_type(3), Ok(()));
}

#[test]
fn a_relocatable_object_or_core_file_is_refused() {
    assert_eq!(of_type(1), Err(ElfError::InvalidType));
    assert_eq!(of_type(4), Err(ElfError::InvalidType));
}
