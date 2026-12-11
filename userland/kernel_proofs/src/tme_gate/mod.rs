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

/*
 * enable_tme reads and writes the TME MSRs, which exist only where CPUID
 * reports TME; on any other part the read raises #GP. It now asks the
 * capability itself. The kernel tme.rs, error.rs and types.rs, mounted as
 * the tree of the memory::encryption; a test that reached rdmsr here would die on
 * the instruction in user mode.
 */

#[allow(dead_code)]
#[path = "../../../../src/memory/encryption/error.rs"]
pub mod error;
#[allow(dead_code)]
#[path = "../../../../src/memory/encryption/types.rs"]
pub mod types;
#[allow(dead_code)]
#[path = "../../../../src/memory/encryption/tme.rs"]
pub mod tme;
/// The SME files as memory::encryption::sme, under the same tree.
pub mod sme;
#[cfg(test)]
mod tests;
