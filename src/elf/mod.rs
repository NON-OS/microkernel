// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The kernel ELF loader: ELF types and constants, errors, ASLR and the
//! loader that maps a capsule image into an address space.

pub mod aslr;
pub mod errors;
pub mod loader;
pub mod types;

pub use types::{DynamicEntry, ElfHeader, ProgramHeader, RelaEntry, SectionHeader, Symbol};

pub use types::{
    elf_class, elf_data, elf_machine, elf_osabi, elf_type, phdr_flags, phdr_type, reloc_type,
    shdr_flags, shdr_type, symbol_bind, symbol_type, ELF_MAGIC,
};

pub use errors::{ElfError, ElfResult};

pub use loader::{get_elf_loader, init_elf_loader, is_initialized, load_elf_entry_into, ElfLoader};

pub use aslr::AslrManager;
