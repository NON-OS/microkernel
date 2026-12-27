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
//! a second drive is not passed over for a blank first one. With no disk up
//! at all the choice waits on past that, resting longer the longer it has
//! waited (`late_rest_ms`), so a drive that comes up late is still served
//! and a port that never does costs an ask a minute at most.

use super::candidate::{Candidate, Choice};
use super::pick::choose;

/// The longest the choice waits for ports that held something but had not
/// come up when they were first walked.
pub const LATE_BUDGET_MS: u64 = 20_000;
/// The rest between asks of the late ports inside the budget.
pub const LATE_PAUSE_MS: u64 = 500;
/// The longest rest between asks past the budget.
pub const LATE_REST_MAX_MS: u64 = 60_000;

/// The rest before the late ports are asked again, `spent_ms` since the
/// first walk ended: a short pause inside the budget, then a quarter of the
/// time waited past it, from a second up to a minute.
pub const fn late_rest_ms(spent_ms: u64) -> u64 {
    if spent_ms < LATE_BUDGET_MS {
        return LATE_PAUSE_MS;
    }
    let rest = (spent_ms - LATE_BUDGET_MS) / 4;
    if rest < 1_000 {
        1_000
    } else if rest > LATE_REST_MAX_MS {
        LATE_REST_MAX_MS
    } else {
        rest
    }
}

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
        None if late > 0 => Decision::Wait,
        None => Decision::Nothing,
    }
}
