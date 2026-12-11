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

/// Where the stdout of one process goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    Own,
    Pipe,
    Parent,
    Null,
}

/// The spawn request bits that carry the route of stdout.
pub const ROUTE_BITS: u32 = 0x3;
/// The spawn request bits that carry the route of the stderr.
pub const STDERR_SHIFT: u32 = 2;
pub const STDERR_BITS: u32 = 0x3 << STDERR_SHIFT;
/// The spawn request bits that carry the route of stdin.
pub const STDIN_SHIFT: u32 = 4;
pub const STDIN_BITS: u32 = 0x3 << STDIN_SHIFT;

/// Links a write may follow up through parents before it is refused.
/// Spawn depth is bounded well below this (child_bounds.rs).
pub const MAX_HOPS: usize = 32;

/// Where the stderr of one process goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrRoute {
    Stdout,
    Pipe,
    Parent,
    Null,
}

/// Where the stdin of one process comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StdinRoute {
    Own,
    Parent,
}

/// The routes of a process, as the spawn request gives them and its PCB keeps
/// them in one byte: stdout in bits 0-1, stderr in bits 2-3, stdin in
/// bits 4-5.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Routes {
    pub stdout: Route,
    pub stderr: ErrRoute,
    pub stdin: StdinRoute,
}

impl Routes {
    /// What every start but MkProcSpawn gets, and a request of zero.
    pub const DEFAULT: Routes = Routes { stdout: Route::Own, stderr: ErrRoute::Stdout, stdin: StdinRoute::Own };

    /// The routes in the reserved word of a spawn request. None when a bit
    /// outside the three fields is set, or the field of stdin holds a value not
    /// yet given a meaning: those are kept for later, so they must be zero.
    pub fn from_request(reserved: u32) -> Option<Routes> {
        if reserved & !(ROUTE_BITS | STDERR_BITS | STDIN_BITS) != 0 {
            return None;
        }
        let stdin = match (reserved & STDIN_BITS) >> STDIN_SHIFT {
            0 => StdinRoute::Own,
            1 => StdinRoute::Parent,
            _ => return None,
        };
        Some(Routes { stdout: Route::from_bits(reserved as u8), stderr: ErrRoute::from_bits(reserved as u8), stdin })
    }

    /// The routes as stored, from their byte.
    pub fn from_bits(bits: u8) -> Routes {
        let stdin = if (bits as u32 & STDIN_BITS) >> STDIN_SHIFT == 1 { StdinRoute::Parent } else { StdinRoute::Own };
        Routes { stdout: Route::from_bits(bits), stderr: ErrRoute::from_bits(bits), stdin }
    }

    pub fn bits(self) -> u8 {
        let stdin = match self.stdin {
            StdinRoute::Own => 0,
            StdinRoute::Parent => 1u8 << STDIN_SHIFT,
        };
        self.stdout.bits() | self.stderr.bits() | stdin
    }
}

impl ErrRoute {
    /// The route as stored, from its two bits of the routes byte.
    pub fn from_bits(bits: u8) -> ErrRoute {
        match (bits as u32 & STDERR_BITS) >> STDERR_SHIFT {
            0 => ErrRoute::Stdout,
            1 => ErrRoute::Pipe,
            2 => ErrRoute::Parent,
            _ => ErrRoute::Null,
        }
    }

    /// Its two bits, in place in the routes byte.
    pub fn bits(self) -> u8 {
        let v = match self {
            ErrRoute::Stdout => 0u8,
            ErrRoute::Pipe => 1,
            ErrRoute::Parent => 2,
            ErrRoute::Null => 3,
        };
        v << STDERR_SHIFT
    }
}

impl Route {
    /// The route as stored, from its two bits.
    pub fn from_bits(bits: u8) -> Route {
        match bits & ROUTE_BITS as u8 {
            0 => Route::Own,
            1 => Route::Pipe,
            2 => Route::Parent,
            _ => Route::Null,
        }
    }

    pub fn bits(self) -> u8 {
        match self {
            Route::Own => 0,
            Route::Pipe => 1,
            Route::Parent => 2,
            Route::Null => 3,
        }
    }
}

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
