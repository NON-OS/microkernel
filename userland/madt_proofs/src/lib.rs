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

//! Host proofs for the MADT parser of the kernel: the walk over its
//! structures, the record of each structure and the dispatch that fills the
//! table registry with processors, IO-APICs, overrides and NMIs. The parser
//! and everything it names are mounted as shipped at the kernel path; the
//! direct map, the broker table check and the log are stand-ins. Everything
//! is built for the tests and the fuzz target alone; a plain build of the
//! library holds nothing.

extern crate alloc;

#[cfg(any(test, fuzzing))]
pub mod arch;
#[cfg(any(test, fuzzing))]
pub mod check;
#[cfg(any(test, fuzzing))]
pub mod hardware;
#[cfg(any(test, fuzzing))]
pub mod log;

#[cfg(test)]
mod tests;
