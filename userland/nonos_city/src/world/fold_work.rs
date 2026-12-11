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
//! Agents at work: tasks opened and closed, files written.

use alloc::string::{String, ToString};

use nonos_eventlog::{Edit, TaskClose, TaskOpen};

use super::city::City;
use super::layout::{district_of, plot, FIRST_PLOT};
use super::parts::{Building, District, Task};

impl City {
    pub(crate) fn task_open(&mut self, t: u64, e: &TaskOpen<'_>) {
        self.tasks.insert(e.task, Task::new(e.agent, e.title.to_string()));
        let agent = self.agent(e.agent, t);
        agent.role = e.role;
        agent.task = Some(e.task);
        agent.halted = false;
    }

    pub(crate) fn task_close(&mut self, t: u64, e: &TaskClose) {
        if let Some(task) = self.tasks.get_mut(&e.task) {
            task.outcome = Some(e.outcome);
        }
        let agent = self.agent(e.agent, t);
        if agent.task == Some(e.task) {
            agent.task = None;
            agent.building = None;
        }
    }

    pub(crate) fn edit(&mut self, t: u64, e: &Edit<'_>) {
        let at = match self.by_path.get(e.path) {
            Some(&at) => at,
            None => self.raise(t, e),
        };
        let b = &mut self.buildings[at];
        b.lines = (b.lines + e.added as u64).saturating_sub(e.removed as u64);
        b.size = e.size;
        b.edits += 1;
        b.edited_ms = t;
        b.task = e.task;
        let agent = self.agent(e.agent, t);
        agent.task = Some(e.task);
        agent.building = Some(at);
    }

    /// A new building for a file never written before, in its district
    /// block, opening a new block when the district is full.
    fn raise(&mut self, t: u64, e: &Edit<'_>) -> usize {
        let name: String = match self.rezoned.get(&e.task) {
            Some(zone) => zone.clone(),
            None => district_of(e.path).to_string(),
        };
        let open = self.by_district.get(&name).copied();
        let open = open.and_then(|d| plot(self.districts[d].buildings).map(|tile| (d, tile)));
        let (district, tile) = match open {
            Some(found) => found,
            None => {
                let block = self.next_block;
                self.districts.push(District { name: name.clone(), block, buildings: 0 });
                self.next_block += 1;
                self.by_district.insert(name, self.districts.len() - 1);
                (self.districts.len() - 1, FIRST_PLOT)
            }
        };
        let d = &mut self.districts[district];
        d.buildings += 1;
        self.buildings.push(Building {
            path: e.path.to_string(),
            district,
            tile,
            size: 0,
            lines: 0,
            edits: 0,
            born_ms: t,
            edited_ms: t,
            task: e.task,
        });
        let at = self.buildings.len() - 1;
        self.by_path.insert(e.path.to_string(), at);
        at
    }
}
