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

//! When the disk to serve is chosen. A disk that carries NONOS is served at
//! once. Otherwise, while a port that held something has not come up yet (a
//! slow disk still spinning up, or one that answered late), the choice waits
//! for it, at most `LATE_BUDGET_MS` past the first walk, so the NONOS disk on
//! a second drive is not passed over for a blank first one.

use super::candidate::{Candidate, Choice};
use super::pick::choose;

/// The longest the choice waits for ports that held something but had not
/// come up when they were first walked.
pub const LATE_BUDGET_MS: u64 = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Serve this candidate.
    Serve(Choice),
    /// Ask the late ports again before choosing.
    Wait,
    /// No disk to serve.
    Nothing,
}

/// The decision over `cands`, with `late` ports not up yet and `spent_ms`
/// since the first walk ended.
pub fn decide(cands: &[Candidate], late: usize, spent_ms: u64) -> Decision {
    match choose(cands) {
        Some(c) if !c.fallback => Decision::Serve(c),
        _ if late > 0 && spent_ms < LATE_BUDGET_MS => Decision::Wait,
        Some(c) => Decision::Serve(c),
        None => Decision::Nothing,
    }
}
