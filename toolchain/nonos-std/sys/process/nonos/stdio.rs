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

//! Stdio: where a child stream goes, how std names it, and the route the kernel keeps for it.

use crate::fmt;
use crate::io;
use crate::sys::fs::File;

use super::limits::{ROUTE_NULL, ROUTE_PARENT, ROUTE_PIPE};
use super::output::output;
use super::pipe::ChildPipe;
use super::relay::Sink;

pub enum Stdio {
    Inherit,
    Null,
    MakePipe,
    ParentStdout,
    ParentStderr,
    /// A file, carried by a relay.
    File(File),
    /// A pipe of another child, carried by a relay.
    Pipe(ChildPipe),
    /// An io::pipe end. NONOS has no io::pipe (sys/pipe stays unsupported),
    /// so no value of one exists to be given here.
    Unopened(&'static str),
}

impl fmt::Debug for Stdio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Stdio::Inherit => "Inherit",
            Stdio::Null => "Null",
            Stdio::MakePipe => "MakePipe",
            Stdio::ParentStdout => "ParentStdout",
            Stdio::ParentStderr => "ParentStderr",
            Stdio::File(_) => "File",
            Stdio::Pipe(_) => "Pipe",
            Stdio::Unopened(_) => "Unopened",
        })
    }
}

/// The route for the stdout of a child, or its stderr when that does not follow
/// stdout, and what a relay carries it on to when the kernel cannot.
pub(super) fn route_out(to: Stdio) -> io::Result<(u32, Option<Sink>)> {
    Ok(match to {
        Stdio::MakePipe => (ROUTE_PIPE, None),
        Stdio::Null => (ROUTE_NULL, None),
        Stdio::Inherit | Stdio::ParentStdout => (ROUTE_PARENT, None),
        Stdio::ParentStderr => (ROUTE_PIPE, Some(Sink::ParentStderr)),
        Stdio::File(file) => (ROUTE_PIPE, Some(Sink::File(file))),
        Stdio::Pipe(pipe) if !pipe.is_output() => (ROUTE_PIPE, Some(Sink::Child(pipe))),
        Stdio::Pipe(_) => {
            return Err(io::const_error!(
                io::ErrorKind::InvalidInput,
                "the output pipe of a child cannot be written as the output of another child"
            ));
        }
        Stdio::Unopened(what) => return Err(io::Error::new(io::ErrorKind::Unsupported, what)),
    })
}

impl From<ChildPipe> for Stdio {
    fn from(pipe: ChildPipe) -> Stdio {
        Stdio::Pipe(pipe)
    }
}

impl From<crate::sys::pipe::Pipe> for Stdio {
    fn from(_pipe: crate::sys::pipe::Pipe) -> Stdio {
        Stdio::Unopened("NONOS has no io::pipe")
    }
}

impl From<io::Stdout> for Stdio {
    fn from(_: io::Stdout) -> Stdio {
        Stdio::ParentStdout
    }
}

impl From<io::Stderr> for Stdio {
    fn from(_: io::Stderr) -> Stdio {
        Stdio::ParentStderr
    }
}

impl From<File> for Stdio {
    fn from(file: File) -> Stdio {
        Stdio::File(file)
    }
}
