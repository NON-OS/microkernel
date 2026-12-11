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
//! The lines of What a building say, from the records alone.

use crate::world::City;

/// How long an edit keeps a building marked as worked on after its agent
/// has gone, as the scaffold stays of the model look.
pub const WORKED_MS: u64 = super::super::building::SCAFFOLD_MS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Its task ran tests and one failed.
    Failing,
    /// An agent is at it, or edited it a moment ago.
    Working,
    /// The tests of its task ran and every one passed.
    Passing,
    /// No test has run for its task yet.
    Untested,
}

/// Building `id` state at `now`. A failure outranks work, and work
/// outranks a pass, so the eye goes first to what needs it.
pub fn state_of(city: &City, id: usize, now: u64) -> State {
    let b = &city.buildings[id];
    let task = city.tasks.get(&b.task).filter(|t| t.tested_ms.is_some());
    if task.is_some_and(|t| t.failed > 0) {
        return State::Failing;
    }
    let worked = city.agents.iter().any(|a| a.building == Some(id) && !a.halted);
    if worked || now.saturating_sub(b.edited_ms) < WORKED_MS {
        return State::Working;
    }
    match task {
        Some(t) if t.passed > 0 => State::Passing,
        _ => State::Untested,
    }
}
