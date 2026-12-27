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

//! When a radio that did not come up is brought up again. Bring-up already
//! gave the chip back whole; after a rest it runs again from the claim on:
//! the first rest `AGAIN_FIRST_MS`, each later one twice the one before, up to
//! `AGAIN_MAX_MS`, for as long as the driver runs. A board this driver cannot
//! run is not brought up again.

use crate::stage::Stage;

pub const AGAIN_FIRST_MS: u64 = 5_000;
pub const AGAIN_MAX_MS: u64 = 300_000;

/// Whether a radio left down at `stage` is brought up again.
pub const fn retries(stage: Stage) -> bool {
    !matches!(stage, Stage::Ready | Stage::NoAirPath)
}

/// The rest before the bring-up after one that failed, `last` the rest
/// before that one.
pub fn next_rest(last: Option<u64>) -> u64 {
    last.map_or(AGAIN_FIRST_MS, |r| r.saturating_mul(2).min(AGAIN_MAX_MS))
}
