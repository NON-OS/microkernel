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

//! The restore as steps, one vfs ask each, so the server loop is never held.
//!
//! An ask vfs did not answer in time leaves the step where it was, to be
//! asked again on a later pass: a slow store makes the restore slow, never
//! finished early with defaults. No crate paths here, so the host proofs
//! mount this file as it is.

/// Where the restore stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Waiting for vfs to load setup and Settings' records from disk.
    Settle,
    /// Reading the marker of the setup.
    Marker,
    /// Reading the answers of the setup.
    Answers,
    /// Reading what Settings kept after setup.
    Values,
    /// Done: what was kept is back, or nothing was kept.
    Finished,
}

/// What one ask got from vfs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Got {
    /// The store has loaded, or the file is there and whole.
    Yes,
    /// Not loaded yet, or the file is absent or refused.
    No,
    /// No answer in time.
    Late,
}

/// Whether the next step may be asked on the next pass, with no gap: the one
/// before it moved the restore on. The gap is for a vfs that has nothing yet.
/// The desktop waits a bounded time for this before its first frame.
pub fn at_once(was: Stage, now: Stage) -> bool {
    was != now
}

/// Why a read of a record gave no bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failed {
    /// vfs says the file is not there.
    Absent,
    /// No answer in time.
    Late,
    /// vfs answered without the file and without saying it is not there:
    /// it may well be (out of handles, a store still loading), so this is
    /// never taken for absent, which would finish with defaults.
    Refused,
}

/// What a read that failed for `why` counts as: only absent moves on.
pub fn got_of(why: Failed) -> Got {
    match why {
        Failed::Absent => Got::No,
        Failed::Late | Failed::Refused => Got::Late,
    }
}

/// The stage after `stage` got `got`.
pub fn next(stage: Stage, got: Got) -> Stage {
    match (stage, got) {
        (_, Got::Late) => stage,
        (Stage::Settle, Got::Yes) => Stage::Marker,
        (Stage::Settle, Got::No) => Stage::Settle,
        (Stage::Marker, Got::Yes) => Stage::Answers,
        (Stage::Answers, Got::Yes) => Stage::Values,
        (Stage::Marker | Stage::Answers, Got::No) => Stage::Finished,
        (Stage::Values | Stage::Finished, _) => Stage::Finished,
    }
}
