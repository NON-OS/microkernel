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
//! if the replay takes it, appended to the NTGE log and mirrored into the
//! NEVL log. The logs a run leaves therefore always replay, and a forge
//! fault that would break a rule stops the run instead of being written.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use agent_graph::boxed::compile;
use agent_graph::event::Event;
use agent_graph::replay::Project;
use agent_graph::Graph;

use super::error::ForgeError;
use super::progress::{event_line, feed_line};
use crate::nevl::{mirror, Feed, Mirror, Nevl};

pub struct Recorder<'g> {
    project: Project<'g>,
    file: File,
    nevl: Nevl,
    mirror: Mirror,
    name: String,
    /// Each task box hash and word, as the box of NEVL runs name them.
    boxes: Vec<([u8; 32], String)>,
    /// Who is told each step as it is recorded, for a person watching.
    say: Option<fn(&str)>,
}

impl<'g> Recorder<'g> {
    /// The logs of a run of `graph`, `log.ntge` and `log.nevl` in `dir`.
    pub fn create(graph: &'g Graph, dir: &Path, name: &str) -> Result<Recorder<'g>, ForgeError> {
        let project = Project::new(graph).map_err(|why| ForgeError::Plan(why.into()))?;
        let (file, nevl) =
            (File::create(dir.join("log.ntge"))?, Nevl::create(&dir.join("log.nevl"))?);
        Recorder::open(project, file, nevl, name)
    }

    pub(super) fn open(
        project: Project<'g>,
        file: File,
        nevl: Nevl,
        name: &str,
    ) -> Result<Recorder<'g>, ForgeError> {
        let boxes = project
            .graph
            .tasks
            .iter()
            .map(|t| compile(t).map(|c| (c.hash, String::from_utf8_lossy(&c.word).into_owned())))
            .collect::<Result<_, _>>()
            .map_err(|why| ForgeError::Plan(why.into()))?;
        let (mirror, name) = (Mirror::default(), name.into());
        Ok(Recorder { project, file, nevl, mirror, name, boxes, say: None })
    }

    pub fn emit(&mut self, task: u16, attempt: u16, event: Event) -> Result<(), ForgeError> {
        let mut log = self.project.log;
        let record = log.append(task, attempt, event);
        self.project.apply(&record).map_err(ForgeError::Refused)?;
        self.file.write_all(&record.bytes())?;
        mirror(
            &mut self.nevl,
            &mut self.mirror,
            self.project.graph,
            &self.name,
            &self.boxes,
            &record,
        )?;
        self.tell(event_line(task, attempt, &record.event));
        Ok(())
    }

    /// The same recorder, telling `say` each step a person would watch.
    pub fn heard_by(mut self, say: Option<fn(&str)>) -> Self {
        self.say = say;
        self
    }

    fn tell(&self, line: Option<String>) {
        if let (Some(say), Some(line)) = (self.say, line) {
            say(&line);
        }
    }

    pub fn project(&self) -> &Project<'g> {
        &self.project
    }

    /// The NEVL log, for the records no NTGE event carries: edits and builds.
    pub fn nevl(&mut self) -> &mut Nevl {
        &mut self.nevl
    }

    /// Appends a record of the agent feed (abi/event_log_agents.md).
    pub fn feed(&mut self, f: &Feed) -> Result<(), ForgeError> {
        self.nevl.append(f.kind(), &f.body())?;
        self.tell(feed_line(f));
        Ok(())
    }

    /// Seals the NEVL log over everything the run recorded.
    pub fn close(&mut self) -> Result<(), ForgeError> {
        Ok(self.nevl.seal()?)
    }
}
