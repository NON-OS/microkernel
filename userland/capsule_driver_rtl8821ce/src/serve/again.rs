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

//! When a radio that did not come up is brought up again. The chip is given
//! back whole (which unmaps all its DMA), and after a rest the bring-up runs
//! from the claim on: the first rest `AGAIN_FIRST_MS`, each later one twice
//! the one before, up to `AGAIN_MAX_MS`, for as long as the driver runs. A
//! chip that left the bus is not brought up again.

use super::Stage;

pub const AGAIN_FIRST_MS: u64 = 5_000;
pub const AGAIN_MAX_MS: u64 = 300_000;

/// Whether a radio left down at `stage` is brought up again.
pub const fn retries(stage: Stage) -> bool {
    matches!(
        stage,
        Stage::NotClaimed
            | Stage::FirmwareFailed
            | Stage::NoDma
            | Stage::EfuseFailed
            | Stage::NoStationAddress
    )
}

/// The next bring-up: when it is due, and the rest that led to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Again {
    pub at_ms: u64,
    pub rest_ms: u64,
}

impl Again {
    /// The bring-up after one that failed at `now_ms`, `last` the one before.
    pub fn after(now_ms: u64, last: Option<Again>) -> Again {
        let rest_ms =
            last.map_or(AGAIN_FIRST_MS, |a| a.rest_ms.saturating_mul(2).min(AGAIN_MAX_MS));
        Again { at_ms: now_ms.saturating_add(rest_ms), rest_ms }
    }
}
