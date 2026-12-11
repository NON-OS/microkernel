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

//! Where the stdout of a process goes, and what a write does when no one is
//! reading. The rules alone, with no kernel state, so kernel_proofs tests
//! them on the host (mod stdio_route); `syscall::microkernel::stdout_write`
//! applies them.
//!
//! The `stdout.<pid>` inbox of a process was the only place its output went,
//! and a full one dropped the write while the writer was told it went
//! through. Nothing drains most capsules, so for them that is right: the
//! inbox fills once and later lines go nowhere, as they always have. A child
//! started with `MkProcSpawn` has a parent that reads it, and for that child
//! a lost line is lost data. So the parent says, at spawn, where the child
//! stdout goes:
//! - `Own` (0, the default and what every other start gets): its own inbox,
//!   a write to a full one dropped.
//! - `Pipe` (1): its own inbox, which its parent reads; a full one makes the
//!   writer wait (EAGAIN) while the parent lives, and is a broken pipe
//!   (EPIPE) once it has gone.
//! - `Parent` (2): wherever the stdout of the parent goes, by the parent
//!   route in turn: the inherited stream.
//! - `Null` (3): nowhere; the write succeeds.
//!
//! Bits 2-3 say where its stderr goes:
//! - `Stdout` (0, the default): wherever its stdout goes, by its stdout
//!   route: one stream, as stderr was before it had a route of its own, and
//!   what a program that writes stderr with MkStdoutWrite gets anyway.
//! - `Pipe` (1): its own `stderr.<pid>` inbox, which its parent reads with
//!   MkProcError; full, as stdout Pipe: wait, or a broken pipe.
//! - `Parent` (2): wherever the stderr of its parent goes, by the parent
//!   stderr route in turn.
//! - `Null` (3): nowhere.
//!
//! Bits 4-5 say where its stdin comes from:
//! - `Own` (0, the default): its own `stdin.<pid>` inbox, which its parent
//!   feeds with MkProcInput and closes with an empty one.
//! - `Parent` (1): what its parent reads, by the stdin route of the parent:
//!   the inherited stream, shared as a Unix child shares those of its parent.
//!
//! Values 2 and 3 are kept, and refused.

mod steps;
mod types;
mod word;

pub use steps::*;
pub use types::*;
pub use word::*;
