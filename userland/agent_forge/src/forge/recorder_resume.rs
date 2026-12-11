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

//! An interrupted run taken up again: its NTGE log replayed into the
//! recorder that goes on writing it.

use std::fs::{self, OpenOptions};
use std::path::Path;

use agent_graph::event::Record;
use agent_graph::replay::{Project, Refusal};
use agent_graph::Graph;

use super::error::ForgeError;
use super::recorder::Recorder;
use crate::nevl::Nevl;

impl<'g> Recorder<'g> {
    /// The logs of an interrupted run of `graph` in `dir`, replayed and
    /// opened to go on. A record cut short by the interruption is dropped;
    /// a log the replay refuses is not resumed.
    pub fn resume(graph: &'g Graph, dir: &Path, name: &str) -> Result<Recorder<'g>, ForgeError> {
        let mut project = Project::new(graph).map_err(|why| ForgeError::Plan(why.into()))?;
        let path = dir.join("log.ntge");
        let bytes = fs::read(&path)?;
        let mut at = 0;
        while at < bytes.len() {
            match Record::read(&bytes[at..]) {
                Ok((r, used)) => {
                    project.apply(&r).map_err(ForgeError::Refused)?;
                    at += used;
                }
                Err(why) if why.starts_with("a record is cut short") => break,
                Err(why) => {
                    return Err(ForgeError::Refused(Refusal { seq: project.log.next, why }))
                }
            }
        }
        let file = OpenOptions::new().append(true).open(&path)?;
        file.set_len(at as u64)?;
        Recorder::open(project, file, Nevl::reopen(&dir.join("log.nevl"))?, name)
    }
}
