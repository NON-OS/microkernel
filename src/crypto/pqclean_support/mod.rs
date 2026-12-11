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

//! Rust glue for the PQClean C archives the kernel build.rs links in.
//!
//! `libc_glue.c` provides the `malloc`/`free`/`exit` symbols PQClean
//! expects from a hosted libc; each one tail-calls into a Rust function
//! exported from `heap`. `randombytes.c` does the same for the
//! `randombytes` entropy hook (`random`). Both C archives are compiled
//! unconditionally by `build.rs`, so these definitions must live outside
//! every PQClean-algorithm feature gate: otherwise a kernel built
//! without (for example) any `mlkem*` feature still pulls libc_glue.o
//! in via the ML-DSA archive and fails to link.

extern crate alloc;

mod heap;
mod random;
pub(crate) use random::drew_cleanly;
