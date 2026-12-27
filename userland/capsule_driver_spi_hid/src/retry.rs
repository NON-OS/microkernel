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

//! How often a device that does not answer is brought up again: half a
//! second apart for the first BRING_UP_TRIES in a row, ten seconds as the
//! bring-up policy's old deadline was, then on a rest that doubles from a
//! second up to a minute, so a pad that powers up late is still driven and
//! a machine whose firmware names one that never answers costs an ask a
//! minute at most. A device that came up and later went away starts afresh.

pub const BRING_UP_TRIES: u32 = 20;
/// The rest between the first tries.
pub const RETRY_MS: u64 = 500;
/// The longest rest between tries.
pub const RETRY_MAX_MS: u64 = 60_000;

/// The rest after `failed` bring-ups in a row.
pub const fn rest_ms(failed: u32) -> u64 {
    if failed < BRING_UP_TRIES {
        return RETRY_MS;
    }
    let doublings = failed - BRING_UP_TRIES;
    let rest = 1_000u64 << if doublings > 6 { 6 } else { doublings };
    if rest > RETRY_MAX_MS {
        RETRY_MAX_MS
    } else {
        rest
    }
}

/// Bring-ups failed in a row.
#[derive(Default)]
pub struct Tries {
    failed: u32,
}

impl Tries {
    /// One more failed: the rest before the next try.
    pub fn failed(&mut self) -> u64 {
        self.failed = self.failed.saturating_add(1);
        rest_ms(self.failed)
    }

    /// Whether the last failure was the one after which tries slow down.
    pub fn slowed(&self) -> bool {
        self.failed == BRING_UP_TRIES
    }
}
