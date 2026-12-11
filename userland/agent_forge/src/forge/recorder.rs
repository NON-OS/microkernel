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

//! The one way an event is written: offered to the replay first, and only
//! if the replay takes it, appended to the log file. The log a run leaves
//! therefore always replays, and a forge fault that would break a rule stops
//! the run instead of being written down.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use agent_graph::event::Event;
use agent_graph::replay::Project;
use agent_graph::Graph;

use super::error::ForgeError;

pub struct Recorder<'g> {
    project: Project<'g>,
    file: File,
}

impl<'g> Recorder<'g> {
    pub fn create(graph: &'g Graph, path: &Path) -> Result<Recorder<'g>, ForgeError> {
        let project = Project::new(graph).map_err(|why| ForgeError::Plan(why.into()))?;
        Ok(Recorder { project, file: File::create(path)? })
    }

    pub fn emit(&mut self, task: u16, attempt: u16, event: Event) -> Result<(), ForgeError> {
        let mut log = self.project.log;
        let record = log.append(task, attempt, event);
        self.project.apply(&record).map_err(ForgeError::Refused)?;
        self.file.write_all(&record.bytes())?;
        Ok(())
    }

    pub fn project(&self) -> &Project<'g> {
        &self.project
    }
}
