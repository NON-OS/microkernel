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

//! The files of the coder, written into the worktree where the box of the task lets
//! them be and refused, with a `refused` event each, where it does not: the
//! same folder rule capsule_linux holds every write in a box to.

use std::fs;
use std::path::Path;

use agent_graph::boxed::{inside, writable};
use agent_graph::event::{Event, What};

use super::error::ForgeError;
use super::steps::Work;
use crate::agents::edits;
use crate::engine::Engine;

/// Writes what `answer` writes; returns the paths that were refused.
pub fn apply<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    wt: &Path,
    answer: &str,
) -> Result<Vec<String>, ForgeError> {
    let task = &w.graph.tasks[usize::from(i)];
    let mut refused = Vec::new();
    for e in edits(answer) {
        if writable(task, e.path.as_bytes()) {
            let at = wt.join(&e.path);
            at.parent().map(fs::create_dir_all).transpose()?;
            fs::write(at, &e.content)?;
        } else {
            w.rec.emit(
                i,
                n,
                Event::Refused { what: What::Write, path: inside(e.path.as_bytes()) },
            )?;
            refused.push(e.path);
        }
    }
    Ok(refused)
}
