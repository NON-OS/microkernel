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

//! The two judges of a change after the coder: the tests in the box (the
//! sealed tests that bind it, and the tester extra tests), then the
//! reviewer reading its diff.

use std::fs;
use std::path::Path;
use std::time::Instant;

use agent_graph::event::{Event, Verdict};
use agent_graph::Role;

use super::error::ForgeError;
use super::steps::{Step, Work};
use crate::agents::{approves, edits, reviewer, tester};
use crate::check::{failures, run_tests, Score};
use crate::engine::Engine;
use crate::jail::Boxed;
use crate::tree::{unified, Change, Tree};

/// Where the file of the tester is seen in the box.
const ADDED: &str = "/tmp/added";

/// The binding sealed tests, then those of the tester, on the worktree `wt`.
pub fn test<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    wt: &Path,
    writes: &[String],
    after: &Tree,
) -> Result<Step<(Score, String)>, ForgeError> {
    let graph = w.graph;
    let task = &graph.tasks[usize::from(i)];
    let stage = w.dir.join("box");
    fs::create_dir_all(&stage)?;
    let binding: Vec<String> = (0..graph.seals.len())
        .filter(|s| w.passing[*s] || task.proves.contains(&(*s as u16)))
        .map(|s| w.sealed[s].0.clone())
        .collect();
    let since = Instant::now();
    let sealed = run_tests(
        &Boxed { stage: &stage, worktree: wt, writes, added: None, tools: &w.cfg.tools },
        &binding,
    );
    w.spent(i, n, 0, since)?;
    let mut added = Vec::new();
    if w.cfg.testers && sealed.iter().all(|o| o.passed) {
        let code: String = after
            .files
            .iter()
            .filter(|(p, _)| writes.iter().any(|f| p.starts_with(&format!("{f}/"))))
            .map(|(p, b)| format!("FILE: {p}\n```\n{}```\n", String::from_utf8_lossy(b)))
            .collect();
        let title = String::from_utf8_lossy(&task.title).into_owned();
        let messages = tester(&w.prompt, &title, &w.proves(i), &code);
        let Step::Go(answer) = w.ask(i, n, Role::Tester, &messages)? else {
            return Ok(Step::Ended);
        };
        // The forge names the file: the name of a tester for it may be one its
        // the runner of the language cannot load, which would fail a good change.
        let ext = binding.first().and_then(|p| p.rsplit_once('.')).map_or("py", |(_, e)| e);
        let name = format!("test_extra.{ext}");
        let extra = edits(&answer).into_iter().find(|e| e.path.ends_with(&format!(".{ext}")));
        if let Some(extra) = extra {
            let dir =
                w.dir.join("added").join(format!("{}-{n}", String::from_utf8_lossy(&task.id)));
            fs::create_dir_all(&dir)?;
            fs::write(dir.join(&name), &extra.content)?;
            let boxed = Boxed {
                stage: &stage,
                worktree: wt,
                writes,
                added: Some(&dir),
                tools: &w.cfg.tools,
            };
            let since = Instant::now();
            added = run_tests(&boxed, &[format!("{ADDED}/{name}")]);
            w.spent(i, n, 0, since)?;
        }
    }
    let report = failures(&[sealed.as_slice(), added.as_slice()].concat());
    Ok(Step::Go((Score::of(&sealed, &added), report)))
}

/// The `tested` event of a score on `tree`.
pub fn tested(s: Score, tree: [u8; 32]) -> Event {
    Event::Tested {
        tree,
        sealed_passed: s.sealed_passed,
        sealed_failed: s.sealed_failed,
        added_passed: s.added_passed,
        added_failed: s.added_failed,
    }
}

/// The reviewer verdict on a change, and its reason when it rejects.
pub fn review<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    change: &[Change],
) -> Result<Step<(Verdict, Option<String>)>, ForgeError> {
    let title = String::from_utf8_lossy(&w.graph.tasks[usize::from(i)].title).into_owned();
    let messages = reviewer(&w.prompt, &title, &w.proves(i), &unified(change));
    let Step::Go(answer) = w.ask(i, n, Role::Reviewer, &messages)? else { return Ok(Step::Ended) };
    Ok(Step::Go(match approves(&answer) {
        true => (Verdict::Approve, None),
        false => (Verdict::Reject, Some(format!("The reviewer rejected it: {}", answer.trim()))),
    }))
}
