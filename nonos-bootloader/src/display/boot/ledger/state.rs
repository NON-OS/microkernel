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

//! What the live ledger holds between events: the lines, in the order the
//! loader runs the checks, and when each started.

use spin::Mutex;

use super::model::{Ledger, Line, Outcome, Status, LINES};
use crate::display::text::Text;

/// The lines, in the order the loader runs the checks.
pub const MEASURE: usize = 0;
pub const SIGNATURE: usize = 1;
pub const ROLLBACK: usize = 2;
pub const PROOF: usize = 3;
pub const IMAGE: usize = 4;

/// A line drawn settled: past its arrival and its fill.
const SETTLED: u32 = u32::MAX;

const fn line(label: &'static [u8]) -> Line {
    Line { label, value: Text::new(), ms: 0, status: Status::Pending, age_ms: SETTLED }
}

pub(super) struct Live {
    pub on: bool,
    /// The checks are followed for the serial mirror, with or without a
    /// screen: on a quiet boot and on a machine with no display too.
    pub mirror: bool,
    pub ledger: Ledger,
    pub started: [u64; LINES],
}

pub(super) const INITIAL: Live = Live {
    on: false,
    mirror: false,
    ledger: Ledger {
        lines: [
            line(b"MEASURE"),
            line(b"SIGNATURE"),
            line(b"ROLLBACK"),
            line(b"PROOF"),
            line(b"IMAGE"),
        ],
        outcome: Outcome::Running,
        elapsed_ms: 0,
        compact: false,
        telemetry: Text::new(),
        remedy: b"",
        code: b"",
        sweep: None,
    },
    started: [0; LINES],
};

pub(super) static LIVE: Mutex<Live> = Mutex::new(INITIAL);
