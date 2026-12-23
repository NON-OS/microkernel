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
//! What went wrong, by name, kept where the person sees it: a record the
//! log would not take, a log the tape could not fold, a look at the machine
//! that failed, a fork, a save to disk or a recording that did not work. The latest is shown
//! for a while after it happened, with how many there have been.

use nonos_eventlog::LogError;

/// How long the latest fault stays on the display, in milliseconds.
pub const SHOWN_MS: u64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Write(LogError),
    Fold(LogError),
    Look(LogError),
    Fork(LogError),
    Save(&'static str),
    Recordings(&'static str),
    Unread(&'static str),
    Paint(&'static str),
}

impl Fault {
    /// What was being done when it failed.
    pub fn what(self) -> &'static str {
        match self {
            Fault::Write(_) => "The log refused a record",
            Fault::Fold(_) => "The log could not be played back",
            Fault::Look(_) => "Looking at the machine failed",
            Fault::Fork(_) => "Forking the recording failed",
            Fault::Save(_) => "Saving the log failed",
            Fault::Recordings(_) => "Opening the recordings failed",
            Fault::Unread(_) => "The kernel said something the city could not read",
            Fault::Paint(_) => "The city could not be drawn",
        }
    }

    /// Why.
    pub fn why(self) -> &'static str {
        match self {
            Fault::Write(e) | Fault::Fold(e) | Fault::Look(e) | Fault::Fork(e) => e.says(),
            Fault::Save(s) | Fault::Recordings(s) | Fault::Unread(s) | Fault::Paint(s) => s,
        }
    }
}

#[derive(Debug, Default)]
pub struct Faults {
    pub last: Option<(u64, Fault)>,
    pub count: u32,
}

impl Faults {
    /// The value of `r`, or, when it failed, nothing, with the failure
    /// named by `name` and kept as the latest at `now`.
    pub fn note<T, E>(
        &mut self,
        now: u64,
        r: Result<T, E>,
        name: impl FnOnce(E) -> Fault,
    ) -> Option<T> {
        match r {
            Ok(v) => Some(v),
            Err(e) => {
                self.raise(now, name(e));
                None
            }
        }
    }

    /// Keeps `fault` as the latest at `now`.
    pub fn raise(&mut self, now: u64, fault: Fault) {
        self.last = Some((now, fault));
        self.count += 1;
    }

    /// The fault to show at `now`, if one is recent enough.
    pub fn shown(&self, now: u64) -> Option<Fault> {
        self.last.filter(|(t, _)| now.saturating_sub(*t) < SHOWN_MS).map(|(_, f)| f)
    }
}
