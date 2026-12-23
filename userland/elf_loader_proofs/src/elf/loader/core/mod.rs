// NONOS Operating System (AGPL-3.0-or-later)
//! The loader passes over a mapped image and the files they call.

#[path = "../../../../../../src/elf/loader/core/entry.rs"]
pub(crate) mod entry;

#[path = "../../../../../../src/elf/loader/core/image_pages.rs"]
pub(crate) mod image_pages;

#[path = "../../../../../../src/elf/loader/core/load_segment/mod.rs"]
pub(crate) mod load_segment;

#[path = "../../../../../../src/elf/loader/core/map_image.rs"]
pub(crate) mod map_image;

pub(crate) mod parse_header;

#[path = "../../../../../../src/elf/loader/core/rela_table.rs"]
mod rela_table;

#[path = "../../../../../../src/elf/loader/core/relocate.rs"]
pub(crate) mod relocate;

#[path = "../../../../../../src/elf/loader/core/relro.rs"]
pub(crate) mod relro;

#[path = "../../../../../../src/elf/loader/core/writable.rs"]
mod writable;

#[path = "../../../../../../src/elf/loader/core/writable_ranges.rs"]
mod writable_ranges;

#[cfg(test)]
#[path = "../../../bounds_tests.rs"]
mod bounds_tests;
#[cfg(fuzzing)]
#[path = "../../../fuzz_glue.rs"]
pub mod fuzz_glue;

#[cfg(test)]
#[path = "../../../relro_note_tests.rs"]
mod relro_note_tests;

#[cfg(test)]
#[path = "../../../map_image_tests.rs"]
mod map_image_tests;

#[cfg(test)]
#[path = "../../../relocate_tests.rs"]
mod relocate_tests;

#[cfg(test)]
#[path = "../../../rela_table_tests.rs"]
mod rela_table_tests;

#[cfg(test)]
#[path = "../../../error_code_tests.rs"]
mod error_code_tests;

#[cfg(test)]
#[path = "../../../window_tests.rs"]
mod window_tests;

#[cfg(test)]
#[path = "../../../image_pages_tests.rs"]
mod image_pages_tests;

#[cfg(test)]
#[path = "../../../type_tests.rs"]
mod type_tests;

#[cfg(test)]
#[path = "../../../promise_tests.rs"]
mod promise_tests;
