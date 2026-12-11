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

//! When the shell asks vfs and the keyring about the sealed list. The
//! shell serves its frame loop on the thread that asks, so a service that
//! gives no answer is asked less and less often: each ask with no answer
//! doubles the wait, up to `ROUND_MAX_MS`, and an answer brings it back.

/// How long between two rounds while the services answer.
pub const ROUND_MS: i64 = 2000;
/// The longest wait between two rounds.
pub const ROUND_MAX_MS: i64 = 8000;

#[derive(Default)]
pub struct Pace {
    asked_ms: Option<i64>,
    wait_ms: i64,
}

impl Pace {
    /// Whether a round is due at `now_ms`; when it is, it is counted.
    pub fn due(&mut self, now_ms: i64) -> bool {
        let wait = self.wait_ms.max(ROUND_MS);
        let due = self.asked_ms.is_none_or(|at| now_ms.saturating_sub(at) >= wait);
        if due {
            self.asked_ms = Some(now_ms);
        }
        due
    }

    /// A service gave no answer this round.
    pub fn quiet(&mut self) {
        self.wait_ms = self.wait_ms.max(ROUND_MS).saturating_mul(2).min(ROUND_MAX_MS);
    }

    /// The services answered this round.
    pub fn heard(&mut self) {
        self.wait_ms = ROUND_MS;
    }
}
