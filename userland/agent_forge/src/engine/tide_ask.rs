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
//! Tide as an engine of the forge: each ask on the model it names, and what
//! the answers spent (`tide_spent`).

use super::abi::{Answer, Ask, Engine, EngineError};
use super::tide::Tide;
use super::tide_cache::fresh;
use super::tide_spent::Spent;

impl Tide {
    /// What Tide has spent since it was made, over every engine it opened.
    pub fn spent(&self) -> Spent {
        self.open.as_ref().map_or(self.spent, |(_, core)| self.spent.plus(Spent::of(core)))
    }

    /// Closes the engine of the model in memory, keeping what it spent.
    pub(super) fn retire(&mut self) {
        if let Some((_, core)) = self.open.take() {
            self.spent = self.spent.plus(Spent::of(&core));
        }
    }
}

impl Engine for Tide {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        self.load(ask.model)?;
        let answer = self.answer(ask);
        // A request cut short leaves its session open: keep nothing of it.
        if let (Err(_), Some((o, core))) = (&answer, self.open.as_mut()) {
            self.spent = self.spent.plus(Spent::of(core));
            *core = fresh(o);
        }
        answer
    }
}
