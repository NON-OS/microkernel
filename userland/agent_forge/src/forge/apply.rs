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
//! them be (the folder rule capsule_linux holds every write in a box to) and
//! no sealed test is touched (agent_graph::rules), and refused, with a
//! `refused` event each, where not.

use std::fs;
use std::path::Path;

use agent_graph::boxed::{inside, writable};
use agent_graph::event::{Event, What};
use agent_graph::rules::write_allowed;

use super::error::ForgeError;
use super::feed_steps::wrote;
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
    let sealed: Vec<Vec<u8>> = w.sealed.iter().map(|(p, _)| p.clone().into_bytes()).collect();
    let mut refused = Vec::new();
    for e in edits(answer) {
        let path = e.path.as_bytes();
        if write_allowed(writable(task, path), path, &sealed) {
            let at = wt.join(&e.path);
            at.parent().map(fs::create_dir_all).transpose()?;
            // A task may name a file as what it writes; the worktree made an
            // empty folder there for the box to bind, and the file takes its
            // place. A folder with anything in it stays, and the write fails.
            if at.is_dir() {
                fs::remove_dir(&at)?;
            }
            wrote(w, (i, n), &e.path, None)?;
            fs::write(at, &e.content)?;
        } else {
            w.rec.emit(
                i,
                n,
                Event::Refused { what: What::Write, path: inside(e.path.as_bytes()) },
            )?;
            let why = match sealed.iter().any(|s| s == path) {
                true => (1, "a sealed test is never written by an agent"),
                false => (0, "outside the folders the task writes"),
            };
            wrote(w, (i, n), &e.path, Some(why))?;
            refused.push(e.path);
        }
    }
    Ok(refused)
}
