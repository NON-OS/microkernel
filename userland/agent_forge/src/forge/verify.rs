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

//! The first judge of a change after the coder: the tests in the box, the
//! sealed tests that bind it and the extra tests of the tester.

use std::fs;
use std::path::Path;
use std::time::Instant;

use agent_graph::event::Event;

use super::error::ForgeError;
use super::extra::{extra as extra_tests, Extra};
use super::feed_steps::cases;
use super::focus::focus;
use super::raised::raised;
use super::stderr::stderr;
use super::steps::{Step, Work};
use super::unraised::unraised;
use crate::check::{failures, run_tests, Score};
use crate::engine::Engine;
use crate::jail::Boxed;
use crate::tree::Tree;

/// The binding sealed tests, then those of the tester, on the worktree `wt`: their
/// counts, their failures as a model reads them, and for each sealed test in
/// the order of the graph whether it ran and passed.
pub fn test<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    wt: &Path,
    writes: &[String],
    after: &Tree,
) -> Result<Step<(Score, String, Vec<bool>)>, ForgeError> {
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
    cases(w, (i, n), true, &sealed)?;
    let mut extra = Extra::default();
    if w.cfg.testers && sealed.iter().all(|o| o.passed) {
        let ext = binding.first().and_then(|p| p.rsplit_once('.')).map_or("py", |(_, e)| e);
        let Step::Go(e) = extra_tests(w, (i, n), (wt, writes), after, ext)? else {
            return Ok(Step::Ended);
        };
        extra = e;
    }
    if extra.aside {
        w.cfg.tell("  set aside: the tests of the tester failed again");
    }
    // Extra tests that are set aside are counted, and are no evidence.
    let shown = if extra.aside { &[][..] } else { extra.ran.as_slice() };
    let mut report = failures(&[sealed.as_slice(), shown].concat());
    let made =
        focus(&w.sealed, &report) + &raised(&w.sealed, &report) + &unraised(&w.sealed, &report);
    let made = made + &stderr(&report);
    report.push_str(&made);
    let now = (w.sealed.iter())
        .map(|(path, _)| sealed.iter().any(|o| o.passed && &o.path == path))
        .collect();
    Ok(Step::Go((Score::of(&sealed, &extra.ran), report, now)))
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
