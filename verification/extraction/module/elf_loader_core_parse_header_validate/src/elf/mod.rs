// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/elf/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/elf/errors/mod.rs"]
pub mod errors;

pub mod loader;

#[path = "../../../../../../src/elf/types/mod.rs"]
pub mod types;

pub use types::{DynamicEntry, ElfHeader, ProgramHeader, RelaEntry, SectionHeader, Symbol};
pub use types::{elf_class, elf_data, elf_machine, elf_osabi, elf_type, phdr_flags, phdr_type, reloc_type, shdr_flags, shdr_type, symbol_bind, symbol_type, ELF_MAGIC};
pub use errors::{ElfError, ElfResult};
