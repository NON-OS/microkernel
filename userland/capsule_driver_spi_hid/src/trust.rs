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

//! Whether the pad's interrupt line is trusted. It must ring once before it
//! is (reads go by the timer until then, so a line the firmware never wired
//! cannot silence input), and the trust lapses after TRUST_MS of quiet, so
//! a missed ring or a line that stopped tracking the pad goes back to timed
//! reads rather than holding them back for good.

/// Quiet on a trusted line this long, and reads go by the timer again.
pub const TRUST_MS: u64 = 5_000;

/// What the loop does with one reading of the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// It rang: read now.
    Read,
    /// Trusted and quiet: nothing to read; look again soon.
    Wait,
    /// No line to go by: read on the timer.
    Timed,
}

/// When the line last rang, while it is trusted.
#[derive(Clone, Copy, Debug, Default)]
pub struct Trust {
    rang_ms: Option<u64>,
}

impl Trust {
    /// The line read `rang` (None: no line, or gpio0 could not say) at
    /// `now_ms`.
    pub fn pace(&mut self, rang: Option<bool>, now_ms: u64) -> Pace {
        match rang {
            Some(true) => {
                self.rang_ms = Some(now_ms);
                Pace::Read
            }
            Some(false) if self.trusted(now_ms) => Pace::Wait,
            _ => {
                self.rang_ms = None;
                Pace::Timed
            }
        }
    }

    fn trusted(&self, now_ms: u64) -> bool {
        self.rang_ms.is_some_and(|at| now_ms.saturating_sub(at) <= TRUST_MS)
    }
}
