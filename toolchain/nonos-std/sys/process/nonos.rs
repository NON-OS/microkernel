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

// std::process on NONOS: a signed program started with MkProcSpawn as this
// the child of the process.
//
// A program is named by its store path without the extension, or by a bare
// name looked up in the PATH the child will see, then under /capsules. Its
// files are read and handed to the kernel, which verifies them as any
// capsule load and bounds the child
// inside the capabilities of this process; this process needs ProcessSpawn.
//
// The arguments of the child go behind the start header that carries its working
// directory and environment (args/nonos.rs reads it on the other side). The
// environment is inherited: those of the parent, with the changes of the Command.
//
// Spawning needs ProcessSpawn. A program without it is told so by spawn, as
// PermissionDenied, and never makes the call: the kernel ends a capsule that
// calls outside its manifest.
//
// The kernel routes each of the streams of a child from its first instruction
// (MkProcSpawn reserved word): its stdout and its stderr each into a pipe
// this process reads (MkProcOutput, MkProcError), on to this process
// stdout or stderr, or nowhere; its stdin from a pipe this process feeds with
// MkProcInput, or from the stdin of this process. Dropping the stdin pipe
// closes it. Reading the stdout of a child and stderr together, as output() does,
// takes from whichever has bytes, so a child blocked on a full stderr pipe
// is never left waiting behind a stdout read. A stream the kernel cannot
// route itself, a file, another child pipe or the other of this process
// streams, is given a pipe and carried by a relay thread (nonos/relay.rs).

pub use crate::ffi::OsString as EnvKey;

mod calls;
mod command;
mod exit;
mod form;
mod limits;
mod output;
mod pipe;
mod pipe_fill;
mod pipe_read;
mod pipe_write;
mod process;
mod program;
mod refusal;
mod relay;
mod request;
mod search;
mod spawn;
mod spawn_attach;
mod spawn_routes;
mod start_blob;
mod stdio;

pub use command::Command;
pub use exit::{ExitCode, ExitStatus, ExitStatusError};
pub use output::{output, read_output};
pub use pipe::ChildPipe;
pub use process::Process;
pub use start_blob::CommandArgs;
pub use stdio::Stdio;
