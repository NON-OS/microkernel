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

//! Steps of a run, offered one at a time to a project.

use agent_graph::event::{Event, Spent};
use agent_graph::replay::Project;
use agent_graph::state::State;
use agent_graph::{Graph, Unit, PROJECT};

use crate::fixture::{tree, APPROVER, CORE};

/// Offers the project its next record; the project moves only if it takes it.
pub fn offer(p: &mut Project, task: u16, attempt: u16, e: Event) -> Result<(), &'static str> {
    let mut log = p.log;
    let r = log.append(task, attempt, e);
    p.apply(&r).map_err(|refusal| refusal.why)
}

/// A project of `g` with its tests sealed and approved.
pub fn approved(g: &Graph) -> Project<'_> {
    let mut p = Project::new(g).unwrap_or_else(|why| panic!("{why}"));
    let root = p.seal_root;
    [Event::Sealed { root }, Event::Approved { root, key: APPROVER }]
        .into_iter()
        .for_each(|e| offer(&mut p, PROJECT, 0, e).unwrap_or_else(|why| panic!("{why}")));
    p
}

/// Offers a step that must be taken.
pub fn ok(p: &mut Project, task: u16, attempt: u16, e: Event) {
    offer(p, task, attempt, e).unwrap_or_else(|why| panic!("{why}"));
}

/// `core` made ready if it is not, and on attempt `n` from tree 1.
pub fn begin(p: &mut Project, n: u16) {
    if p.runs[usize::from(CORE)].state != State::Ready {
        ok(p, CORE, 0, Event::Ready);
    }
    let box_hash = p.boxes[usize::from(CORE)];
    ok(p, CORE, n, Event::Attempt { base: tree(1), box_hash });
}

pub fn exhausted(unit: Unit) -> Event {
    Event::Exhausted { spent: Spent::Unit(unit) }
}
