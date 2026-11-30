// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's ELF types and the loader files the relocation pass needs.

#[path = "../../../../src/elf/errors/mod.rs"]
pub mod errors;

#[allow(clippy::derivable_impls)]
#[path = "../../../../src/elf/types/mod.rs"]
pub mod types;

pub mod loader;
