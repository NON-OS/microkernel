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

//! What the ledger shows: one line for each real check, its status, its
//! value and its time, and how the boot came out. Filled by the loader as
//! the work happens; never on a timer.

use crate::display::text::Text;

/// A check: not reached, done and passed, or refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Pending,
    Passed,
    Refused,
}

#[derive(Clone, Copy)]
pub struct Line {
    pub label: &'static [u8],
    pub value: Text,
    pub ms: u32,
    pub status: Status,
}

/// The checks, in the order the loader runs them.
pub const LINES: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// Checks are still running.
    Running,
    /// Every check passed: the ledger collapses to one line.
    Verified,
    /// The check at this line refused the boot.
    Refused(usize),
}

#[derive(Clone, Copy)]
pub struct Ledger {
    pub lines: [Line; LINES],
    pub outcome: Outcome,
    /// Milliseconds since the loader started.
    pub elapsed_ms: u32,
    /// The quiet path: labels and states only, values on a key press.
    pub compact: bool,
    /// The release, the commit and the display mode, for the telemetry row.
    pub telemetry: Text,
    /// What to do and the code that names the refusal, when there is one.
    pub remedy: &'static [u8],
    pub code: &'static [u8],
    /// The one beat once every check has passed: a light across the mark,
    /// in thousandths of the way from its left to its right.
    pub sweep: Option<u32>,
}

impl Ledger {
    /// The checks that have passed: the stroke of the mark is drawn this far.
    pub fn passed(&self) -> usize {
        self.lines.iter().filter(|l| l.status == Status::Passed).count()
    }
}
