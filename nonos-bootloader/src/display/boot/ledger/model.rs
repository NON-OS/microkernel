// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What the ledger holds: one line for each real check, its status, what it
//! found and its time, and how the boot came out. Filled by the loader as
//! the work happens; never on a timer.

use crate::display::text::Text;

/// A check: not reached, done and passed, or refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Pending,
    Running,
    Unchecked,
    Passed,
    Refused,
}

#[derive(Clone, Copy)]
pub struct Line {
    pub label: &'static [u8],
    pub value: Text,
    /// How long the check took; None while it has not settled, and where the
    /// machine gave no clock to measure it with.
    pub ms: Option<u32>,
    pub status: Status,
}

/// The checks, in the order the loader runs them.
pub const LINES: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// Checks are still running.
    Running,
    /// Every check was made and passed, or this machine or this entry left
    /// it out; the lines say which.
    Verified,
    /// The check at this line refused the boot.
    Refused(usize),
}

#[derive(Clone, Copy)]
pub struct Ledger {
    pub lines: [Line; LINES],
    pub outcome: Outcome,
    /// Milliseconds from the start of the loader clock to the verdict.
    pub elapsed_ms: Option<u32>,
}

impl Ledger {
    /// Whether no check is still to come and none refused.
    pub fn settled(&self) -> bool {
        self.lines.iter().all(|l| matches!(l.status, Status::Passed | Status::Unchecked))
    }
}
