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

//! Host proofs for the Arm table parsers of the kernel: DBG2, GTDT, PPTT
//! and the GIC structures of the MADT, each of which takes a firmware table
//! as bytes and reads no pointer. They are mounted as shipped at the kernel
//! path; the loaders that map a table are not. Everything is built for the
//! tests and the fuzz target alone; a plain build of the library holds
//! nothing.

extern crate alloc;

#[cfg(any(test, fuzzing))]
pub mod arch;
#[cfg(any(test, fuzzing))]
pub mod check;

#[cfg(test)]
mod tests;
