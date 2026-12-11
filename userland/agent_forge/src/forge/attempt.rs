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

//! One attempt at a task: a worktree from the green tree, the coder files
//! written only where the box of the task allows, the binding tests run in the box,
//! the testers' extra tests, the reviewer, and the merge or the rewind.

use std::fs;

use agent_graph::event::{Event, Verdict, Why};
use agent_graph::rules::{bound_green, may_merge};
use agent_graph::{Role, Unit};

use super::again::again;
use super::apply::apply;
use super::error::ForgeError;
use super::guard::{guard, rewind, Failed, Next};
use super::pay::{pay, paying};
use super::resume::{settle_green, stage_green};
use super::review::review;
use super::ship::example;
use super::steps::{Step, Work};
use super::trace::edits;
use super::verify::{test, tested};
use crate::agents::{coder, written, CoderBrief};
use crate::engine::Engine;
use crate::tree::{changes, diff_hash, Tree};

pub fn attempt<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    told: Option<&str>,
    failed: &mut Failed,
) -> Result<Next, ForgeError> {
    let graph = w.graph;
    let task = &graph.tasks[usize::from(i)];
    let writes: Vec<String> =
        task.writes.iter().map(|f| String::from_utf8_lossy(f).into_owned()).collect();
    let wt = w.dir.join("wt").join(format!("{}-{n}", String::from_utf8_lossy(&task.id)));
    w.green.write(&wt)?;
    writes.iter().try_for_each(|f| fs::create_dir_all(wt.join(f)))?;
    let base = w.green.hash();
    let box_hash = w.rec.project().boxes[usize::from(i)];
    w.rec.emit(i, n, Event::Attempt { base, box_hash })?;

    let title = String::from_utf8_lossy(&task.title).into_owned();
    let proves = w.proves(i);
    let how = paying(w.cfg, task.limit.get(Unit::Nox));
    let brief = CoderBrief {
        prompt: &w.prompt,
        task: &title,
        writes: &writes,
        proves: &proves,
        tree: &w.green,
        failure: told,
        pay: how.as_deref(),
    };
    let asked = coder(&brief);
    let Step::Go(answer) = w.ask(i, n, Role::Coder, &asked)? else { return Ok(Next::Ended) };
    pay(w, i, n, &answer)?;
    let refused = apply(w, i, n, &wt, &answer)?;
    let after = Tree::read(&wt)?;
    let change = changes(&w.green, &after);
    let diff = diff_hash(&change);
    edits(w, i, &change)?;
    if let Some(end) = guard(w, (i, n, base), &change, diff, &refused, failed, told)? {
        return Ok(end);
    }

    let Step::Go((score, report, now)) = test(w, i, n, &wt, &writes, &after)? else {
        return Ok(Next::Ended);
    };
    if w.over(i)? {
        return Ok(Next::Ended);
    }
    let tree = after.hash();
    w.rec.emit(i, n, tested(score, tree))?;
    let proves: Vec<bool> =
        (0..w.sealed.len()).map(|s| task.proves.contains(&(s as u16))).collect();
    if !bound_green(&proves, &w.passing, &now) {
        failed.push((base, diff));
        return rewind(
            w,
            (i, n, base),
            Why::Red,
            format!("{}\nThe tests failed:\n{report}{}", written(&change), again(told, &report)),
        );
    }
    // Every sealed test passed; what failed, if anything, is that of the tester.
    let evidence = (!report.is_empty()).then_some(report.as_str());
    let Step::Go((verdict, rejected)) = review(w, i, n, &change, evidence)? else {
        return Ok(Next::Ended);
    };
    w.rec.emit(i, n, Event::Reviewed { diff, verdict })?;
    if let Some(reason) = rejected {
        failed.push((base, diff));
        return rewind(w, (i, n, base), Why::Rejected, format!("{}\n{reason}", written(&change)));
    }
    if !may_merge(&proves, &w.passing, &now, verdict == Verdict::Approve) {
        // The reviewer approved a change whose bound tests did not all pass:
        // the rule, not the reviewer, has the last word.
        failed.push((base, diff));
        return rewind(w, (i, n, base), Why::Red, written(&change));
    }
    stage_green(&w.dir, &after)?;
    w.rec.emit(i, n, Event::Merged { tree })?;
    settle_green(&w.dir)?;
    example(w, i, n, &asked, &answer)?;
    task.proves.iter().for_each(|s| w.passing[usize::from(*s)] = true);
    w.green = after;
    Ok(Next::Merged)
}
