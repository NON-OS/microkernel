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

//! What each route does at a write: where the next hop goes, who may drain
//! a child stream, and what a full stream answers.

use super::types::{ErrRoute, Route};

/// What a write does at one process on its way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Into the inbox of this process, by this route (Own or Pipe).
    Inbox(Route),
    /// On to this process parent stdout.
    ToParent,
    /// Nowhere, and it succeeds.
    Discard,
}

pub fn step(route: Route) -> Step {
    match route {
        Route::Own | Route::Pipe => Step::Inbox(route),
        Route::Parent => Step::ToParent,
        Route::Null => Step::Discard,
    }
}

/// What a stderr write does at one process on its way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrStep {
    /// On along this process stdout route, from this process.
    AsStdout,
    /// Into the `stderr.<pid>` inbox of this process, as a pipe.
    Inbox,
    /// On to this process parent stderr.
    ToParent,
    /// Nowhere, and it succeeds.
    Discard,
}

pub fn err_step(route: ErrRoute) -> ErrStep {
    match route {
        ErrRoute::Stdout => ErrStep::AsStdout,
        ErrRoute::Pipe => ErrStep::Inbox,
        ErrRoute::Parent => ErrStep::ToParent,
        ErrRoute::Null => ErrStep::Discard,
    }
}

/// Why a drain of the output of a child was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NotTheParent;

/// Whether the process `caller` may drain the output of a process whose
/// parent is `parent` (MkProcOutput, MkProcError): only that parent, and
/// never pid 0, which is no process. `parent` is None for a pid with no
/// living or retained record, and nobody may read that.
pub fn may_drain(caller: u32, parent: Option<u32>) -> Result<(), NotTheParent> {
    match parent {
        Some(p) if caller != 0 && p == caller => Ok(()),
        _ => Err(NotTheParent),
    }
}

/// Whether the output of a process whose parent is `parent` has a reader:
/// only a process may drain it (`may_drain`), so a child of the kernel,
/// parent 0, has none, and nothing it prints is kept for one.
pub fn has_reader(parent: Option<u32>) -> bool {
    parent.is_some_and(|p| may_drain(p, Some(p)).is_ok())
}

/// Whether the output of an ended process is kept until its parent drains
/// it: never a thread's, whose inbox holds its replies, and only output
/// with a reader. A child of the kernel kept would hold one of the few slots
/// of the kept (process/exit/postmortem.rs) until a real child pushed it out.
pub fn kept_after_end(parent: u32, leader: bool) -> bool {
    leader && has_reader(Some(parent))
}

/// What a write to a full inbox, reached by `route`, comes to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Full {
    /// Dropped, and the write reported done: nothing reads this inbox.
    Drop,
    /// The writer is told to wait and write again (EAGAIN).
    Wait,
    /// The reader has gone: a broken pipe (EPIPE).
    Broken,
}

pub fn when_full(route: Route, reader_alive: bool) -> Full {
    match route {
        Route::Pipe if reader_alive => Full::Wait,
        Route::Pipe => Full::Broken,
        _ => Full::Drop,
    }
}

/// Whether a write that reached an inbox is also copied to the boot serial:
/// only when the process that wrote it and the process whose inbox took it
/// both hold Debug, so an inherited stream never carries a child to serial
/// on the Debug of its parent.
pub fn mirrors_to_serial(writer_debug: bool, owner_debug: bool) -> bool {
    writer_debug && owner_debug
}
