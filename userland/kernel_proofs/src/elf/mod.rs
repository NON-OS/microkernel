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

// The real ELF error and type definitions (self-contained), plus the header and
// program-header-bounds parsing the capsule loader runs on untrusted ELF bytes.
#[path = "../../../../src/elf/errors/mod.rs"]
pub mod errors;

#[path = "../../../../src/elf/types/mod.rs"]
pub mod types;

pub mod loader;

#[cfg(test)]
mod default_tests;
#[cfg(test)]
mod writable_tests;

mod surface;
pub use surface::{parse_header, program_header_bounds};
