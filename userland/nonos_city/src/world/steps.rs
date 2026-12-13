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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! Where the work of the agents stands, in the five steps a person follows:
//! plan, write the code, test it, review it, ship it. Each step is waiting,
//! happening now, done, or failed, read from the work the feed folded.

use super::work::Work;

/// Planner, coder, tester and reviewer, as the feed numbers the roles.
pub const ROLE_NAMES: [&str; 4] = ["Planner", "Coder", "Tester", "Reviewer"];

pub const STEP_NAMES: [&str; 5] = ["Plan", "Write code", "Test", "Review", "Ship"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Waiting,
    Now,
    Done,
    Failed,
}

/// The crew member with `role`, if the run has one.
pub fn by_role(work: &Work, role: u8) -> Option<&super::work::Crew> {
    work.crew.values().find(|c| c.role == role)
}

/// Whether the latest run of the tests failed any case.
pub fn tests_failed(work: &Work) -> bool {
    work.cases.iter().any(|c| c.result == 0)
}

/// The five steps of the work, in order.
pub fn steps(work: &Work) -> [Step; 5] {
    let coder = by_role(work, 1);
    let reviewer = by_role(work, 3);
    let verdict = reviewer.and_then(|r| r.review.as_ref()).map(|v| v.0);
    let landed = work.crew.values().any(|c| c.landed > 0);
    let tested = !work.cases.is_empty();
    // The tests are done once the tests the tester added have run too.
    let (tester_absent, added) = (by_role(work, 2).is_none(), work.cases.iter().any(|c| !c.sealed));
    let wrote = coder.is_some_and(|c| !c.said.is_empty() && !c.speaking);
    let done = [
        work.goal.is_some(),
        wrote && (tested || coder.is_some_and(|c| c.writing.is_none())),
        (tested && !tests_failed(work) && (tester_absent || added)) || verdict.is_some(),
        verdict == Some(0),
        landed,
    ];
    let failed = [false, false, tested && tests_failed(work), verdict == Some(1), false];
    let started = !work.crew.is_empty();
    let mut out = [Step::Waiting; 5];
    let mut now_given = !started;
    for (i, o) in out.iter_mut().enumerate() {
        *o = if failed[i] {
            now_given = true;
            Step::Failed
        } else if done[i] {
            Step::Done
        } else if !now_given {
            now_given = true;
            Step::Now
        } else {
            Step::Waiting
        };
    }
    out
}
