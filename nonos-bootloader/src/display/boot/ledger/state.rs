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

const fn line(label: &'static [u8]) -> Line {
    Line { label, value: Text::new(), ms: None, status: Status::Pending }
}

pub(super) struct Live {
    /// The checks are followed, on the display, as lines, or both.
    pub started: bool,
    pub ledger: Ledger,
    /// The counter when each check started (clock.rs).
    pub since: [Option<u64>; LINES],
}

pub(super) static LIVE: Mutex<Live> = Mutex::new(Live {
    started: false,
    ledger: Ledger {
        lines: [
            line(b"MEASURE"),
            line(b"SIGNATURE"),
            line(b"ROLLBACK"),
            line(b"PROOF"),
            line(b"IMAGE"),
        ],
        outcome: Outcome::Running,
        elapsed_ms: None,
    },
    since: [None; LINES],
});
