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

//! The coder files and edits, written into the worktree where the task
//! box lets them be (the folder rule capsule_linux holds every write in a
//! box to) and no sealed test is touched (agent_graph::rules), and refused,
//! with a `refused` event each, where not. An edit (`EDIT:`, agents::patch)
//! applies to the file as the worktree has it, or as an earlier attempt of
//! the task left it (apply_last), or not at all.

use std::fs;
use std::path::Path;

use agent_graph::boxed::{inside, writable};
use agent_graph::event::{Event, What};
use agent_graph::rules::write_allowed;

use super::apply_last::on_last;
use super::error::ForgeError;
use super::feed_steps::wrote;
use super::steps::Work;
use crate::agents::{edits, patched, patches};
use crate::engine::Engine;

/// What the writes of an answer came to: the paths refused, and the edits that
/// did not apply, each with the hunk that missed.
#[derive(Default)]
pub struct Applied {
    pub refused: Vec<String>,
    pub missed: Vec<(String, usize)>,
}

impl Applied {
    /// What the coder is told of its edits that did not apply.
    pub fn told(&self) -> String {
        if self.missed.is_empty() {
            return String::new();
        }
        let each: Vec<String> =
            self.missed.iter().map(|(p, k)| format!("{p} (hunk {})", k + 1)).collect();
        format!(
            "These EDIT hunks did not apply, and their files are as they were: {}. A hunk's \
             SEARCH lines must be copied exactly from the file as it is, and occur in it once; \
             add lines round them to make them unique, or write the whole file with FILE:.\n",
            each.join(", ")
        )
    }
}

/// Writes what `answer` writes: whole files, then edits.
pub fn apply<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    wt: &Path,
    answer: &str,
) -> Result<Applied, ForgeError> {
    let mut done = Applied::default();
    for e in edits(answer) {
        if allowed(w, (i, n), &e.path)? {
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
            done.refused.push(e.path);
        }
    }
    for p in patches(answer) {
        if !allowed(w, (i, n), &p.path)? {
            done.refused.push(p.path);
            continue;
        }
        let at = wt.join(&p.path);
        let old = fs::read(&at).ok().and_then(|b| String::from_utf8(b).ok());
        let here = old.as_deref().map_or(Err(0), |old| patched(old, &p.hunks));
        let id = String::from_utf8_lossy(&w.graph.tasks[usize::from(i)].id).into_owned();
        match here.or_else(|k| on_last(&w.dir, (&id, i, n), &p.path, &p.hunks).ok_or(k)) {
            Ok(new) => {
                at.parent().map(fs::create_dir_all).transpose()?;
                wrote(w, (i, n), &p.path, None)?;
                fs::write(at, new)?;
            }
            Err(k) => done.missed.push((p.path, k)),
        }
    }
    Ok(done)
}

/// Whether the task may write `path`; a refusal is recorded and fed.
fn allowed<E: Engine>(w: &mut Work<E>, (i, n): (u16, u16), path: &str) -> Result<bool, ForgeError> {
    let task = &w.graph.tasks[usize::from(i)];
    let sealed: Vec<Vec<u8>> = w.sealed.iter().map(|(p, _)| p.clone().into_bytes()).collect();
    let bytes = path.as_bytes();
    if write_allowed(writable(task, bytes), bytes, &sealed) {
        return Ok(true);
    }
    w.rec.emit(i, n, Event::Refused { what: What::Write, path: inside(bytes) })?;
    let why = match sealed.iter().any(|s| s == bytes) {
        true => (1, "a sealed test is never written by an agent"),
        false => (0, "outside the folders the task writes"),
    };
    wrote(w, (i, n), path, Some(why))?;
    Ok(false)
}
