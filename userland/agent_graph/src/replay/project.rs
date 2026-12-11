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

//! Where the whole project stands, and the events of the project.

use alloc::vec::Vec;

use super::run::Run;
use super::status::{Refusal, Status};
use super::task;
use crate::boxed;
use crate::encode::graph_hash;
use crate::event::{Event, Log, Record};
use crate::graph::{Graph, PROJECT};
use crate::hash::seal_root;
use crate::state::State;

pub struct Project<'g> {
    pub graph: &'g Graph,
    pub seal_root: [u8; 32],
    /// The box hash of each task, in task order.
    pub boxes: Vec<[u8; 32]>,
    pub sealed: bool,
    /// The key that approved the sealed tests.
    pub approver: Option<[u8; 32]>,
    pub runs: Vec<Run>,
    /// The green tree of the project: the last merged tree, or the first base.
    pub green: Option<[u8; 32]>,
    pub log: Log,
    /// The final tree and the package that shipped it.
    pub shipped: Option<([u8; 32], [u8; 32])>,
}

impl<'g> Project<'g> {
    /// A project with no records yet. Fails only for a graph `text::parse`
    /// would have refused.
    pub fn new(graph: &'g Graph) -> Result<Project<'g>, &'static str> {
        let boxes = graph
            .tasks
            .iter()
            .map(|t| boxed::compile(t).map(|c| c.hash))
            .collect::<Result<_, _>>()?;
        Ok(Project {
            graph,
            seal_root: seal_root(&graph.seals),
            boxes,
            sealed: false,
            approver: None,
            runs: graph.tasks.iter().map(|_| Run::new()).collect(),
            green: None,
            log: Log::new(graph_hash(graph)),
            shipped: None,
        })
    }

    pub fn status(&self) -> Status {
        match (self.approver, self.shipped) {
            (_, Some(_)) => Status::Shipped,
            (None, _) => Status::Unapproved,
            _ if self.runs.iter().any(|r| matches!(r.state, State::Exhausted | State::Blocked)) => {
                Status::Stopped
            }
            _ => Status::Running,
        }
    }

    /// Applies the next record, or refuses it and leaves the project as it was.
    pub fn apply(&mut self, r: &Record) -> Result<(), Refusal> {
        let refuse = |why| Refusal { seq: r.seq, why };
        if r.seq != self.log.next || r.prev != self.log.head {
            return Err(refuse("the record is not the next one in the log"));
        }
        if r.event.is_task() != (r.task != PROJECT) {
            return Err(refuse("the record's task does not fit its kind"));
        }
        match r.task {
            PROJECT => self.project_event(&r.event).map_err(refuse)?,
            _ => task::apply(self, r).map_err(refuse)?,
        }
        self.log.next += 1;
        self.log.head = r.link();
        Ok(())
    }

    fn project_event(&mut self, e: &Event) -> Result<(), &'static str> {
        match *e {
            Event::Sealed { root } if !self.sealed && self.log.next == 0 => {
                match root == self.seal_root {
                    true => self.sealed = true,
                    false => return Err("the sealed root is not the graph's"),
                }
            }
            Event::Approved { root, key } if self.sealed && self.approver.is_none() => {
                match root == self.seal_root {
                    true => self.approver = Some(key),
                    false => return Err("the approved root is not the graph's"),
                }
            }
            Event::Shipped { tree, package } if self.status() == Status::Running => {
                if !self.runs.iter().all(|r| r.state == State::Merged) || self.green != Some(tree) {
                    return Err("a project ships only its green tree, once every task merged");
                }
                self.shipped = Some((tree, package));
            }
            _ => return Err("the project event is not the next one its state allows"),
        }
        Ok(())
    }

    /// A fold of every record, or the first it refuses.
    pub fn replay(graph: &'g Graph, records: &[Record]) -> Result<Project<'g>, Refusal> {
        let mut p = Project::new(graph).map_err(|why| Refusal { seq: 0, why })?;
        records.iter().try_for_each(|r| p.apply(r))?;
        Ok(p)
    }
}
