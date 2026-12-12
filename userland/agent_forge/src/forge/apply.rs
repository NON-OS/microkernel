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
//! the task left it (apply_last), or not at all; an edit with no hunk of a
//! file the worktree does not have is that file whole.

use std::fs;
use std::path::Path;

use agent_graph::boxed::{inside, writable};
use agent_graph::event::{Event, What};
use agent_graph::rules::write_allowed;

use super::applied::Applied;
use super::apply_last::on_last;
use super::error::ForgeError;
use super::feed_steps::wrote;
use super::steps::Work;
use crate::agents::{edits, hunkless, patched, patches, Edit};
use crate::engine::Engine;

/// What the writes of an answer came to: the paths refused, and the edits that
/// did not apply, each with the hunk that missed.
pub fn apply<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    wt: &Path,
    answer: &str,
) -> Result<Applied, ForgeError> {
    let mut done = Applied::default();
    let mut whole: Vec<Edit> = edits(answer);
    for (path, text) in hunkless(answer) {
        match whole.iter().any(|e| e.path == path) || wt.join(&path).exists() {
            true => done.hunkless.push(path),
            false => whole.push(Edit { path, content: text.into_bytes() }),
        }
    }
    for e in whole {
        if allowed(w, (i, n), &e.path, &mut done)? {
            let at = wt.join(&e.path);
            room(&at)?;
            wrote(w, (i, n), &e.path, None)?;
            fs::write(at, &e.content)?;
        }
    }
    for p in patches(answer) {
        if !allowed(w, (i, n), &p.path, &mut done)? {
            continue;
        }
        if p.hunks.iter().all(|(search, replace)| search == replace) {
            done.same.push(p.path);
            continue;
        }
        let at = wt.join(&p.path);
        let old = fs::read(&at).ok().and_then(|b| String::from_utf8(b).ok());
        let here = old.as_deref().map_or(Err(0), |old| patched(old, &p.hunks));
        let id = String::from_utf8_lossy(&w.graph.tasks[usize::from(i)].id).into_owned();
        match here.or_else(|k| on_last(&w.dir, (&id, i, n), &p.path, &p.hunks).ok_or(k)) {
            Ok(new) => {
                room(&at)?;
                wrote(w, (i, n), &p.path, None)?;
                fs::write(at, new)?;
            }
            Err(k) => done.miss(p.path, k, &p.hunks[k].0, &w.sealed),
        }
    }
    super::carried::carried(w, (i, n), wt, answer, done)
}

/// Makes room for a file at `at`. A task may name a file as what it writes;
/// the worktree made an empty folder there for the box to bind, and the
/// file takes its place. A folder with anything in it stays, and the write
/// fails.
pub(super) fn room(at: &Path) -> std::io::Result<()> {
    at.parent().map(fs::create_dir_all).transpose()?;
    if at.is_dir() {
        fs::remove_dir(at)?;
    }
    Ok(())
}

/// Whether the task may write `path`; a refusal is recorded and fed.
pub(super) fn allowed<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    path: &str,
    done: &mut Applied,
) -> Result<bool, ForgeError> {
    let task = &w.graph.tasks[usize::from(i)];
    let sealed: Vec<Vec<u8>> = w.sealed.iter().map(|(p, _)| p.clone().into_bytes()).collect();
    let bytes = path.as_bytes();
    if write_allowed(writable(task, bytes), bytes, &sealed) {
        return Ok(true);
    }
    w.rec.emit(i, n, Event::Refused { what: What::Write, path: inside(bytes) })?;
    done.refused.push(path.to_string());
    let why = match sealed.iter().any(|s| s == bytes) {
        true => {
            done.sealed.push(path.to_string());
            (1, "a sealed test is never written by an agent")
        }
        false => (0, "outside the folders the task writes"),
    };
    wrote(w, (i, n), path, Some(why))?;
    Ok(false)
}
