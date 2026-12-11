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

//! ELF64 on-disk types: declares the constant, dynamic, header, program,
//! reloc, section and symbol modules, re-exports their structs and constants
//! and aliases `Rela` to `RelaEntry`.

mod constants;
mod dynamic;
mod header;
mod program;
mod reloc;
mod section;
mod symbol;

pub use constants::*;
pub use dynamic::DynamicEntry;
pub use header::ElfHeader;
pub use program::ProgramHeader;
pub use reloc::RelaEntry;
pub use section::SectionHeader;
pub use symbol::{Symbol, SymbolEntry};

pub type Rela = RelaEntry;
