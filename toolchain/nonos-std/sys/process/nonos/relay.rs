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

//! A child stream the kernel cannot route itself, carried by a thread of
//! this process: a file, another child pipe, or the other of this
//! the streams of the process. The kernel routes a child streams only to a pipe
//! this process holds, to this process stream of the same name, or
//! nowhere, so for anything else the child is given a pipe and a relay
//! thread copies between that pipe and where the stream was asked to go.
//!
//! The relay ends when its source ends: the output pipe of the child once the
//! child is gone and drained, or the file or upstream pipe the stdin of a child is
//! fed from. Process::wait joins it, so a wait returns only once everything
//! the child wrote has reached its file, and an error the relay met is
//! returned there.

use super::ChildPipe;
use crate::io::{self, Write};
use crate::sys::fs::File;
use crate::thread::{self, JoinHandle};

/// Where a relay takes bytes from.
pub enum Source {
    /// A child stdout or stderr pipe.
    Child(ChildPipe),
    /// A file, read to its end, for the stdin of a child.
    File(File),
}

/// Where a relay puts them.
pub enum Sink {
    /// The stdin pipe of a child, closed when the relay ends.
    Child(ChildPipe),
    File(File),
    ParentStdout,
    ParentStderr,
}

/// One relay, running.
pub type Relay = JoinHandle<io::Result<()>>;

/// Start a thread copying `from` into `to` until `from` ends.
pub fn start(from: Source, to: Sink) -> io::Result<Relay> {
    thread::Builder::new().name("nonos-relay".into()).spawn(move || pump(from, to))
}

/// Wait for every relay, returning the first error any of them met.
pub fn join(relays: &mut Vec<Relay>) -> io::Result<()> {
    let mut first = Ok(());
    for relay in relays.drain(..) {
        let ended = match relay.join() {
            Ok(ended) => ended,
            Err(_) => Err(io::const_error!(io::ErrorKind::Other, "a stream relay panicked")),
        };
        if first.is_ok() {
            first = ended;
        }
    }
    first
}

fn pump(mut from: Source, mut to: Sink) -> io::Result<()> {
    let mut chunk = [0u8; super::limits::OUT_CHUNK];
    // Once the stdin of a child is gone, what it would have read is dropped, so
    // the child feeding it is not left blocked on a pipe nobody reads, as a
    // Unix writer is not once its reader has closed.
    let mut gone = false;
    loop {
        let n = match &mut from {
            Source::Child(pipe) => pipe.read(&mut chunk)?,
            Source::File(file) => file.read(&mut chunk)?,
        };
        if n == 0 {
            return Ok(());
        }
        if gone {
            continue;
        }
        match put(&mut to, &chunk[..n]) {
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe && matches!(to, Sink::Child(_)) => {
                // A child that stops reading its stdin, or ends, is how a
                // pipe reader finishes; a file fed in has nobody left to read
                // the rest.
                if matches!(from, Source::File(_)) {
                    return Ok(());
                }
                gone = true;
            }
            other => other?,
        }
    }
}

fn put(to: &mut Sink, data: &[u8]) -> io::Result<()> {
    match to {
        Sink::ParentStdout => io::stdout().write_all(data),
        Sink::ParentStderr => io::stderr().write_all(data),
        Sink::Child(pipe) => whole(data, |d| pipe.write(d)),
        Sink::File(file) => whole(data, |d| file.write(d)),
    }
}

fn whole(mut data: &[u8], mut write: impl FnMut(&[u8]) -> io::Result<usize>) -> io::Result<()> {
    while !data.is_empty() {
        let n = write(data)?;
        if n == 0 {
            return Err(io::const_error!(io::ErrorKind::WriteZero, "a stream relay wrote nothing"));
        }
        data = &data[n..];
    }
    Ok(())
}
