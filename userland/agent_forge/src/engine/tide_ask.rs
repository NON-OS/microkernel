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
//! Tide as an engine of the forge: each ask on the model it names, and the
//! count of the waves that made the answers.

use super::abi::{Answer, Ask, Engine, EngineError};
use super::tide::Tide;
use super::tide_cache::fresh;

impl Tide {
    /// The waves the engine of the model in memory has run since it was
    /// opened, and the drafted tokens they kept.
    pub fn passes(&self) -> Option<(u64, u64)> {
        let (_, core) = self.open.as_ref()?;
        let status = core.status(0);
        Some((status.waves, status.drafted_accepted))
    }
}

impl Engine for Tide {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        self.load(ask.model)?;
        let answer = self.answer(ask);
        // A request cut short leaves its session open: keep nothing of it.
        if let (Err(_), Some((o, core))) = (&answer, self.open.as_mut()) {
            *core = fresh(o);
        }
        answer
    }
}
