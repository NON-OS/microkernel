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

//! The new child given the pipes its routes asked for, and a relay for each stream the kernel
//! cannot route.

use crate::io;
use crate::process::StdioPipes;

use super::limits::STDIN_PARENT;
use super::pipe::ChildPipe;
use super::process::{close_input, Process};
use super::relay;
use super::relay::{Sink, Source};
use super::spawn_routes::Routes;

/// A relay that cannot start ends the child, which would block on a stream
/// nobody carries.
pub(super) fn attach(pid: u32, routes: Routes) -> io::Result<(Process, StdioPipes)> {
    let Routes { input, in_pipe, out_pipe, err_pipe, out_sink, err_sink, in_source, .. } = routes;
    let mut process = Process { pid, status: None, relays: Vec::new() };
    let mut pipes = StdioPipes { stdin: None, stdout: None, stderr: None };
    if in_pipe {
        pipes.stdin = Some(ChildPipe::input(pid));
    } else if in_source.is_none() && input != STDIN_PARENT {
        close_input(pid);
    }
    if out_pipe {
        pipes.stdout = Some(ChildPipe::output(pid));
    }
    if err_pipe {
        pipes.stderr = Some(ChildPipe::error(pid));
    }
    let started = [
        out_sink.map(|to| (Source::Child(ChildPipe::output(pid)), to)),
        err_sink.map(|to| (Source::Child(ChildPipe::error(pid)), to)),
        in_source.map(|from| (from, Sink::Child(ChildPipe::input(pid)))),
    ];
    for (from, to) in started.into_iter().flatten() {
        match relay::start(from, to) {
            Ok(r) => process.relays.push(r),
            Err(e) => {
                // A child with a stream nobody carries would block on it:
                // it is ended, and the relays already started end with it.
                process.kill()?;
                return Err(e);
            }
        }
    }
    Ok((process, pipes))
}
