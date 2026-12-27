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

//! How often the firmware is restarted after it failed: after 1 s, 10 s and
//! 60 s, then each rest twice the one before, up to `REST_MAX_MS`, for as long
//! as the capsule runs; the count starts again once the radio has run ten
//! minutes without a failure.

/// The rests before the first tries.
const RESTS_MS: [u64; 3] = [1_000, 10_000, 60_000];
/// The longest rest: past the table, a restart at most this often.
pub const REST_MAX_MS: u64 = 300_000;
/// A failure this long after the last one starts the count again.
pub const FORGIVE_MS: u64 = 600_000;

/// The restarts tried since the count last started.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Restarts {
    tries: u8,
    last_ms: Option<u64>,
}

impl Restarts {
    pub const NEW: Self = Self { tries: 0, last_ms: None };

    /// The restarts tried so far, counted to 255.
    pub fn tries(&self) -> u8 {
        self.tries
    }

    /// A failure at `now_ms`: when to try the next restart.
    pub fn after_failure(&mut self, now_ms: u64) -> u64 {
        if self.last_ms.is_some_and(|t| now_ms.saturating_sub(t) >= FORGIVE_MS) {
            self.tries = 0;
        }
        let rest = rest_ms(self.tries);
        self.tries = self.tries.saturating_add(1);
        self.last_ms = Some(now_ms);
        now_ms.saturating_add(rest)
    }
}

/// The rest before the try after `tries` tries.
fn rest_ms(tries: u8) -> u64 {
    let last = RESTS_MS.len() - 1;
    match RESTS_MS.get(usize::from(tries)) {
        Some(&rest) => rest,
        None => {
            let doubled = u32::from(tries).saturating_sub(last as u32).min(16);
            RESTS_MS[last].saturating_mul(1 << doubled).min(REST_MAX_MS)
        }
    }
}
