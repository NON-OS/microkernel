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

//! Where the three streams of a child go, resolved before the spawn: a route the kernel keeps, or a
//! pipe a relay carries on.

use crate::io;

use super::command::Command;
use super::limits::{ROUTE_PARENT, ROUTE_PIPE, STDERR_AS_STDOUT, STDIN_PARENT};
use super::relay::{Sink, Source};
use super::stdio::{route_out, Stdio};

/// The routes of the three streams of a child, and what a relay carries.
pub(super) struct Routes {
    pub(super) out: u32,
    pub(super) err: u32,
    pub(super) input: u32,
    pub(super) in_pipe: bool,
    pub(super) out_pipe: bool,
    pub(super) err_pipe: bool,
    pub(super) out_sink: Option<Sink>,
    pub(super) err_sink: Option<Sink>,
    pub(super) in_source: Option<Source>,
}

impl Command {
    pub(super) fn routes(&mut self, default: Stdio, needs_stdin: bool) -> io::Result<Routes> {
        let stdin =
            self.stdin.take().unwrap_or(if needs_stdin { Stdio::Inherit } else { Stdio::Null });
        let stdout = self.stdout.take().unwrap_or(match default {
            Stdio::MakePipe => Stdio::MakePipe,
            Stdio::Null => Stdio::Null,
            _ => Stdio::Inherit,
        });
        let stderr = self.stderr.take().unwrap_or(match default {
            Stdio::MakePipe => Stdio::MakePipe,
            Stdio::Null => Stdio::Null,
            _ => Stdio::Inherit,
        });
        let (in_pipe, out_pipe, err_pipe) = (
            matches!(stdin, Stdio::MakePipe),
            matches!(stdout, Stdio::MakePipe),
            matches!(stderr, Stdio::MakePipe),
        );
        // Where the stdout and stderr of the child go, which the kernel
        // applies from its first instruction: a pipe, the stream of that name
        // of this process, or nowhere. Anything else goes into a pipe a relay
        // carries on. stderr sent to the stdout of this process follows the
        // stdout of the child while that goes there too.
        let (out, out_sink) = route_out(stdout)?;
        let (err, err_sink) = match stderr {
            Stdio::ParentStdout if out == ROUTE_PARENT => (STDERR_AS_STDOUT, None),
            Stdio::ParentStdout => (ROUTE_PIPE, Some(Sink::ParentStdout)),
            Stdio::ParentStderr => (ROUTE_PARENT, None),
            other => route_out(other)?,
        };
        let (input, in_source) = match stdin {
            // The child reads what this process reads, as a Unix child shares
            // the stdin of its parent.
            Stdio::Inherit => (STDIN_PARENT, None),
            Stdio::File(file) => (0, Some(Source::File(file))),
            Stdio::Pipe(pipe) if pipe.is_output() => (0, Some(Source::Child(pipe))),
            Stdio::Pipe(_) => {
                return Err(io::const_error!(
                    io::ErrorKind::InvalidInput,
                    "the stdin pipe of a child cannot be read as the stdin of another child"
                ));
            }
            Stdio::Unopened(what) => return Err(io::Error::new(io::ErrorKind::Unsupported, what)),
            // A pipe this side feeds, or nothing: the stdin of the child itself.
            Stdio::MakePipe | Stdio::Null | Stdio::ParentStdout | Stdio::ParentStderr => (0, None),
        };
        Ok(Routes { out, err, input, in_pipe, out_pipe, err_pipe, out_sink, err_sink, in_source })
    }
}
