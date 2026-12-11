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

//! The extra tests a tester writes for a task. It is asked once, on the
//! first change that passes the sealed tests, and its file is kept and run
//! again on every later one: the coder is held to one set of extra tests,
//! not to a new one each attempt. A kept file that failed a change the
//! reviewer then rejected, and fails the next change the sealed tests pass
//! too, is set aside: the coder was told of it, the sealed tests are the
//! specification, and the reviewer reads that change on the diff alone.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use agent_graph::Role;

use super::error::ForgeError;
use super::feed_steps::cases;
use super::steps::{Step, Work};
use crate::agents::{edits, tester};
use crate::check::{evidence, parses, run_tests, Outcome};
use crate::engine::Engine;
use crate::jail::Boxed;
use crate::tree::Tree;

/// Where the file of the tester is seen in the box.
const ADDED: &str = "/tmp/added";

/// What the tests of the tester said of one change.
#[derive(Default)]
pub struct Extra {
    /// Each file that ran and judged the change, passed or failed.
    pub ran: Vec<Outcome>,
    /// Whether a failure among them is set aside, and no evidence.
    pub aside: bool,
}

/// Where task `i` keeps the file of its tester, and the mark that a failure of
/// it was told to the coder.
fn kept<E: Engine>(w: &Work<E>, i: u16) -> (PathBuf, PathBuf) {
    let id = String::from_utf8_lossy(&w.graph.tasks[usize::from(i)].id).into_owned();
    let added = w.dir.join("added");
    (added.join(&id), added.join(format!("{id}.told")))
}

/// Marks that the coder of task `i` is told the tests of its tester failed.
pub fn told<E: Engine>(w: &Work<E>, i: u16) -> Result<(), ForgeError> {
    Ok(fs::write(kept(w, i).1, "")?)
}

/// The tests of the tester of task `i`, in files ending `ext`, run on the
/// change in `wt`, which passed every sealed test that binds it.
pub fn extra<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    (wt, writes): (&Path, &[String]),
    after: &Tree,
    ext: &str,
) -> Result<Step<Extra>, ForgeError> {
    let (dir, mark) = kept(w, i);
    // The forge names the file: the name a tester gives it may be one the
    // runner of its language cannot load, which would fail a good change,
    // or one that is not a test file at all, which would pass a bad one.
    let name = format!("test_extra.{ext}");
    if !dir.join(&name).exists() {
        let Step::Go(answer) = asked(w, (i, n), writes, after, &name)? else {
            return Ok(Step::Ended);
        };
        let Some(file) = edits(&answer).into_iter().next() else {
            return Ok(Step::Go(Extra::default()));
        };
        fs::create_dir_all(&dir)?;
        fs::write(dir.join(&name), &file.content)?;
    }
    let stage = w.dir.join("box");
    let tools = &w.cfg.tools;
    let boxed = Boxed { stage: &stage, worktree: wt, writes, added: Some(&dir), tools };
    let (since, path) = (Instant::now(), format!("{ADDED}/{name}"));
    let mut ran = Vec::new();
    // A file cut off or garbled tests nothing, and a failure that is not an
    // assertion on code the sealed tests already ran is a mistake of the tester.
    if parses(&boxed, &path) {
        ran = run_tests(&boxed, &[path]);
        cases(w, (i, n), false, &ran)?;
        ran.retain(|o| o.passed || evidence(&o.path, &o.output));
    }
    w.spent(i, n, 0, since)?;
    if ran.is_empty() {
        // A file that judges nothing is not kept: the tester is asked again.
        fs::remove_file(dir.join(&name))?;
    }
    let aside = ran.iter().any(|o| !o.passed) && mark.exists();
    Ok(Step::Go(Extra { ran, aside }))
}

/// The answer of the tester for the code task `i` wrote under `writes`.
fn asked<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    writes: &[String],
    after: &Tree,
    name: &str,
) -> Result<Step<String>, ForgeError> {
    let code: String = (after.files.iter())
        .filter(|(p, _)| writes.iter().any(|f| p.starts_with(&format!("{f}/"))))
        .map(|(p, b)| format!("FILE: {p}\n```\n{}```\n", String::from_utf8_lossy(b)))
        .collect();
    let title = String::from_utf8_lossy(&w.graph.tasks[usize::from(i)].title).into_owned();
    let messages = tester(&w.prompt, &title, &w.proves(i), &code, name);
    w.ask(i, n, Role::Tester, &messages)
}
