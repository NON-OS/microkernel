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
//! The host runs the waves between messages: for every model, sessions
//! with work are woken, the interactive lane steps, then a wave runs.

use super::{Host, Service};
use crate::tide::IoError;

impl Service {
    /// One wave on every model, of at most `width` sessions each beyond
    /// those that always ride. Returns the tokens made.
    pub fn step(&mut self, host: &mut dyn Host, width: usize) -> Result<usize, IoError> {
        let mut made = 0;
        for m in self.models.iter_mut() {
            m.engine.wake_busy(host.vault()).map_err(|_| IoError::Device)?;
            let (runner, draft) = host.runners(m.handle, m.draft);
            let Some(runner) = runner else { continue };
            made += m.engine.step_interactive(runner, None)?;
            made += m.engine.step(runner, draft, width)?;
        }
        Ok(made)
    }

    /// Whether any session on any model has work.
    pub fn busy(&self) -> bool {
        self.models.iter().any(|m| m.engine.status(0).sessions_active > 0)
    }
}
