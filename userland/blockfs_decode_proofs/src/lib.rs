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

//! Host proofs for the BlockFS superblock and node decoders: the code that
//! turns disk bytes into a mount, and that a storage capsule takes over. The
//! encoders, decoders, constants and byte helpers are mounted as shipped
//! under `crate::fs`; only the error type and the hash are stand-ins, because
//! the kernel ones pull in the block layer and the kernel crypto. Everything
//! is built for the tests and the fuzz targets alone; a plain build of the
//! library holds nothing.

#[cfg(any(test, fuzzing))]
pub mod check;
#[cfg(any(test, fuzzing))]
pub mod crypto;
#[cfg(any(test, fuzzing))]
pub mod fs;

#[cfg(test)]
mod tests;
