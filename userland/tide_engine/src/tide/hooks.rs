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
//! What a host may add to a wave besides its rows: a lane to run between
//! units, whole units held in memory, the experts of a fitted model kept in
//! memory, routed experts kept across waves, a profile to record, and the
//! first unit of the next wave read while the last of this one computes.

use super::{ExpertCache, Held, Profile, Recent};
use core::cell::{Cell, RefCell};

/// Waves that follow one another: a wave told `more` starts the first unit
/// of the next while it computes its last, so the drive does not wait out
/// the head, and marks it `started` for the next wave to take as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chain {
    /// Another wave follows this one.
    pub more: bool,
    /// The first units of this one the wave before started.
    pub started: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Hooks<'a> {
    /// Called after each unit: where an interactive lane runs its own
    /// tokens, so a chat waits for a unit and never for a whole wave.
    pub between: Option<&'a dyn Fn()>,
    /// The experts of a fitted model, read from memory rather than the drive.
    pub experts: Option<&'a ExpertCache>,
    /// Whole units held in memory, never read by the wave (`Held`).
    pub held: Option<&'a Held>,
    /// Routed experts kept across waves within a budget (`Recent`).
    pub recent: Option<&'a RefCell<Recent>>,
    /// Where the wave records which experts its rows chose.
    pub profile: Option<&'a RefCell<Profile>>,
    /// Waves chained one to the next (`Chain`); without it each wave starts
    /// its own first unit and leaves none started behind it.
    pub chain: Option<&'a Cell<Chain>>,
    /// Units read ahead of the one computed, 1 when 0; a mixture of
    /// experts reads 1 whatever this says.
    pub reach: usize,
}
