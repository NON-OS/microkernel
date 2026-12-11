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

//! A task past one of its limits, tokens or wall time, is ended there.

use agent_graph::event::{Event, Spent};
use agent_graph::Unit;

use super::error::ForgeError;
use super::steps::Work;
use crate::engine::Engine;

impl<E: Engine> Work<'_, '_, E> {
    /// Ends task `i` if it has gone past a limit; says whether it did.
    pub fn over(&mut self, i: u16) -> Result<bool, ForgeError> {
        let run = &self.rec.project().runs[usize::from(i)];
        let limit = self.graph.tasks[usize::from(i)].limit;
        let past = |u: Unit| match u {
            Unit::Wall => run.used.get(u) > limit.get(u) * 1000,
            _ => run.used.get(u) > limit.get(u),
        };
        let attempt = run.attempt;
        match [Unit::Tokens, Unit::Wall].into_iter().find(|u| past(*u)) {
            Some(u) => {
                self.rec.emit(i, attempt, Event::Exhausted { spent: Spent::Unit(u) })?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
}
