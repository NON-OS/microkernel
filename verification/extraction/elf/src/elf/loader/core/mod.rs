// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/elf/loader/core/` this crate reaches, each included by #[path].
pub mod parse_header;
#[path = "../../../../../../../src/elf/loader/core/writable.rs"]
pub mod writable;
