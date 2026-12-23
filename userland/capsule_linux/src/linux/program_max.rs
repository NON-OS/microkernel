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

//! The largest program this personality installs, binds and runs, and the
//! largest library it maps executable: 256 MiB, which LLVM shared library
//! (about 145 MB, which Rust and Clang both map) is inside.
//! Every reader of a whole program holds to this one number, so raising it
//! is one edit (s3 2026-10-26 large-programs letter, step 1). The kernel
//! hashes a program up to its own MAX_ELF (local_image.rs), the vfs keeps
//! a file up to MAX_FILE_BYTES, and the heap of a run must hold a program
//! whole (heap.rs): all three are held to at least this. A library mapped to
//! run is held in pages of its own instead (call/mem/map_exec_held.rs).

pub const PROGRAM_MAX: u32 = 256 << 20;
