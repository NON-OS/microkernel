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
//! Agents are met in the records that name them: the first record naming an
//! id brings a builder into the city.

use super::city::City;
use super::parts::Agent;

impl City {
    /// The agent with this id, met now if it was not before.
    pub(crate) fn agent(&mut self, id: u16, t: u64) -> &mut Agent {
        let at = match self.agents.iter().position(|a| a.id == id) {
            Some(at) => at,
            None => {
                self.agents.push(Agent {
                    id,
                    role: nonos_eventlog::Role::Builder,
                    task: None,
                    building: None,
                    from: None,
                    moved_ms: t,
                    seen_ms: t,
                    halted: false,
                });
                self.agents.len() - 1
            }
        };
        let agent = &mut self.agents[at];
        agent.seen_ms = t;
        agent
    }
}
