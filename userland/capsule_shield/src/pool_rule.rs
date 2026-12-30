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

//! How many workers the prover has: every online core but one.
//!
//! A proof keeps each of its workers busy for the whole of its half a
//! minute or more, so a worker on every core left the desktop no CPU of
//! its own while it ran. One core is always the desktop's: a machine of
//! `n` cores proves on `n - 1`, and one of a single core proves on that
//! one worker, which the kernel's tick takes the CPU from at the end of
//! each slice, so the desktop runs between its slices. Never none.

/// The workers of a machine with `cores` online.
pub const fn workers_for(cores: usize) -> usize {
    if cores > 1 {
        cores - 1
    } else {
        1
    }
}

#[cfg(test)]
#[path = "pool_rule_test.rs"]
mod pool_rule_test;
