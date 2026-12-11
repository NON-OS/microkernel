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

//! The events of a task: each moves its run only as section 4 allows, and only
//! with what it claims matching where the run stands.

use super::project::Project;
use super::run::Tested;
use super::status::Status;
use super::usage::{add, over, reached};
use crate::event::{Event, Record, Spent, Verdict, Why};
use crate::graph::Unit;
use crate::rules::{loop_ended, rewind_allowed};
use crate::state::State;

pub fn apply(p: &mut Project, r: &Record) -> Result<(), &'static str> {
    if p.status() == Status::Unapproved {
        return Err("no task moves before the sealed tests are approved");
    }
    if p.shipped.is_some() {
        return Err("the project has shipped");
    }
    let i = usize::from(r.task);
    let graph = p.graph;
    let task = graph.tasks.get(i).ok_or("the record names a task the graph does not have")?;
    let merged = |d: &u16| p.runs[usize::from(*d)].state == State::Merged;
    let ends = |d: &u16| matches!(p.runs[usize::from(*d)].state, State::Exhausted | State::Blocked);
    let all_merged = task.after.iter().all(merged);
    let dep_ended =
        matches!(r.event, Event::Blocked { dep } if task.after.contains(&dep) && ends(&dep));
    let box_hash = p.boxes[i];
    let green = p.green;
    let run = &mut p.runs[i];
    let current = r.attempt == run.attempt && r.attempt > 0;
    let gone = over(&run.used, &task.limit);
    match r.event {
        Event::Ready if run.state == State::Pending && !all_merged => {
            return Err("a task is ready once its dependencies merged")
        }
        Event::Ready => run.go(State::Ready)?,
        Event::Blocked { .. } if !dep_ended => {
            return Err("a task is blocked only by a dependency that ended without merging")
        }
        Event::Blocked { .. } => run.go(State::Blocked)?,
        Event::Attempt { base, box_hash: b } => {
            if r.attempt != run.attempt.wrapping_add(1) || b != box_hash {
                return Err("an attempt is the next one, in the task's own box");
            }
            if green.is_some_and(|g| g != base) {
                return Err("an attempt starts from the project's green tree");
            }
            if reached(&run.used, &task.limit, Unit::Attempts) {
                return Err("the task has no attempts left");
            }
            run.go(State::Building)?;
            add(&mut run.used, Unit::Attempts, 1);
            (run.attempt, run.base, run.tested, run.reviewed) = (r.attempt, Some(base), None, None);
            p.green.get_or_insert(base);
        }
        _ if !current => return Err("the event is not about the attempt under way"),
        Event::Refused { .. } if run.state == State::Building => {}
        Event::Used { tokens, wall_ms } if run.state.is_running() => {
            add(&mut run.used, Unit::Tokens, tokens);
            add(&mut run.used, Unit::Wall, wall_ms);
        }
        Event::Spend { amount, granted, .. } if run.state.is_running() => {
            let mut after = run.used;
            add(&mut after, Unit::Nox, amount);
            if granted && after.get(Unit::Nox) > task.limit.get(Unit::Nox) {
                return Err("a granted spend is over the task's nox limit");
            }
            if granted {
                run.used = after;
            }
        }
        Event::Repeat { .. } if run.state == State::Building => {
            run.repeats = run.repeats.saturating_add(1)
        }
        Event::Exhausted { spent } => {
            let ran_out = match spent {
                Spent::Loop => loop_ended(run.repeats),
                Spent::Unit(u) => reached(&run.used, &task.limit, u),
            };
            if !ran_out {
                return Err("a task is exhausted only by what it has run out of");
            }
            run.go(State::Exhausted)?;
        }
        _ if gone.is_some() => return Err("the task is over its limit; it can only end exhausted"),
        Event::Tested { tree, sealed_failed, added_failed, .. } => {
            run.go(State::Testing)?;
            let (green, red) = (sealed_failed == 0, sealed_failed + added_failed > 0);
            run.tested = Some(Tested { tree, green, red });
        }
        Event::Reviewed { .. } if !run.tested.is_some_and(|t| t.green) => {
            return Err("only a green change is reviewed")
        }
        Event::Reviewed { diff, verdict } => {
            run.go(State::Reviewing)?;
            run.reviewed = Some((diff, verdict == Verdict::Approve));
        }
        Event::Merged { tree } => {
            let approved = run.reviewed.is_some_and(|(_, ok)| ok);
            if !approved || run.tested.map(|t| t.tree) != Some(tree) {
                return Err("only the tested tree a reviewer approved merges");
            }
            run.go(State::Merged)?;
            p.green = Some(tree);
        }
        Event::Rewound { tree, why } => {
            let fits = match why {
                Why::Red => run.tested.is_some_and(|t| t.red),
                Why::Rejected => run.reviewed.is_some_and(|(_, ok)| !ok),
                Why::Outside | Why::Stuck => true,
            };
            if !run.base.is_some_and(|b| rewind_allowed(&b, &tree, fits)) {
                return Err("a rewind names its cause and puts back the attempt's base");
            }
            run.go(State::Rewound)?;
        }
        Event::Example { hash } if run.state == State::Merged => run.examples.push(hash),
        _ => return Err("the event does not fit the task's state"),
    }
    Ok(())
}
