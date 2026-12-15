// NONOS Operating System (AGPL-3.0-or-later)
#[path = "../../../../../../../src/elf/loader/core/parse_header/bounds.rs"]
mod bounds;
#[path = "../../../../../../../src/elf/loader/core/parse_header/header.rs"]
mod header;
#[path = "../../../../../../../src/elf/loader/core/parse_header/program_entry.rs"]
mod program_entry;

#[path = "../../../../../../../src/elf/loader/core/parse_header/validate.rs"]
mod validate;

pub(crate) use bounds::program_header_bounds;
pub(crate) use header::parse_elf_header;
pub(crate) use program_entry::parse_program_header_at;
pub(crate) use validate::validate_elf;
