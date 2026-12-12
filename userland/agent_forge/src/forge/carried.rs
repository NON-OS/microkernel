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
//! The files of a close attempt that its mend left out. A coder told that
//! most checks pass is asked for an edit of the files it is shown under
//! "It wrote" (agents::MEND), on a worktree put back where that attempt
//! started; a model edits the file the failure is in and leaves the rest,
//! which the attempt then lacks. Benchmark project 32-dijkstra edited
//! src/graphs/dijkstra.py of three files twice, and both times its tests
//! failed to import the package whose src/graphs/__init__.py was gone.
//! Each shown file the worktree does not have is written as the attempt
//! it was shown from left it: the bytes of that attempt, the same as shown.
//! An answer with no FILE and no EDIT mends nothing, and is left as empty.

use std::fs;
use std::path::Path;

use super::applied::Applied;
use super::apply::{allowed, room};
use super::error::ForgeError;
use super::feed_steps::wrote;
use super::steps::Work;
use crate::agents::{edits, mends, patches};
use crate::engine::Engine;

/// `done`, after each file attempt `n` of task `i` was shown as one to
/// mend and does not have in `wt` is written there as shown, where its
/// `answer` wrote or edited a file.
pub fn carried<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    wt: &Path,
    answer: &str,
    mut done: Applied,
) -> Result<Applied, ForgeError> {
    let told = fs::read_to_string(w.dir.join("told").join(format!("{i}.txt"))).unwrap_or_default();
    if !mends(&told) || edits(answer).is_empty() && patches(answer).is_empty() {
        return Ok(done);
    }
    let id = String::from_utf8_lossy(&w.graph.tasks[usize::from(i)].id).into_owned();
    let paths: Vec<&str> = told.lines().filter_map(|l| l.strip_prefix("FILE: ")).collect();
    for path in paths {
        let at = wt.join(path);
        let was =
            |k: u16| fs::read_to_string(w.dir.join("wt").join(format!("{id}-{k}")).join(path));
        let shown = (1..n)
            .filter_map(|k| was(k).ok())
            .find(|was| told.contains(&format!("FILE: {path}\n```\n{was}```")));
        let Some(text) = shown.filter(|_| !at.exists()) else { continue };
        if allowed(w, (i, n), path, &mut done)? {
            room(&at)?;
            wrote(w, (i, n), path, None)?;
            fs::write(at, text)?;
        }
    }
    Ok(done)
}
