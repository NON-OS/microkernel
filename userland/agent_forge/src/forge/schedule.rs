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

//! The order tasks run in: the first ready task in task order, one at a
//! time, each until it merges or ends; a task whose dependency ended is
//! blocked rather than run. A task a resumed run finds started goes on from
//! the attempt after its last, told why its last attempt failed.

use agent_graph::event::{Event, Spent};
use agent_graph::state::State;
use agent_graph::Unit;

use super::allowances::{allow_task, revoke_task};
use super::attempt::attempt;
use super::error::ForgeError;
use super::guard::{Failed, Next};
use super::nearest::nearest;
use super::steps::Work;
use super::told::{keep_told, told_of};
use crate::engine::Engine;

pub fn build_all<E: Engine>(w: &mut Work<E>) -> Result<(), ForgeError> {
    loop {
        block(w)?;
        let p = w.rec.project();
        let ready = |i: &usize| {
            matches!(p.runs[*i].state, State::Pending | State::Ready | State::Rewound)
                && w.graph.tasks[*i]
                    .after
                    .iter()
                    .all(|d| p.runs[usize::from(*d)].state == State::Merged)
        };
        match (0..w.graph.tasks.len()).find(ready) {
            Some(i) => task(w, i as u16)?,
            None => return Ok(()),
        }
    }
}

/// Blocks every pending task one of whose dependencies ended without merging,
/// until no more can be.
fn block<E: Engine>(w: &mut Work<E>) -> Result<(), ForgeError> {
    loop {
        let p = w.rec.project();
        let ended =
            |d: &u16| matches!(p.runs[usize::from(*d)].state, State::Exhausted | State::Blocked);
        let found = (0..w.graph.tasks.len()).find_map(|i| {
            let dep = w.graph.tasks[i].after.iter().find(|d| ended(d))?;
            (p.runs[i].state == State::Pending).then_some((i as u16, *dep))
        });
        match found {
            Some((i, dep)) => w.rec.emit(i, 0, Event::Blocked { dep })?,
            None => return Ok(()),
        }
    }
}

/// Task `i` from its start to its merge or end, its agent allowed to pay
/// only for that while.
fn task<E: Engine>(w: &mut Work<E>, i: u16) -> Result<(), ForgeError> {
    allow_task(w, i)?;
    attempts(w, i)?;
    revoke_task(w, i)
}

fn attempts<E: Engine>(w: &mut Work<E>, i: u16) -> Result<(), ForgeError> {
    let limit = w.graph.tasks[usize::from(i)].limit.get(Unit::Attempts);
    let mut told = told_of(&w.dir, i)?;
    // A note or error told two attempts back and back again is as stuck as one told twice in a row.
    let mut heard = told.clone();
    let mut failed: Failed = Vec::new();
    let run = &w.rec.project().runs[usize::from(i)];
    let mut ready = run.state == State::Ready;
    let mut n = run.attempt + 1;
    loop {
        if u64::from(n) > limit {
            return w.rec.emit(i, n - 1, Event::Exhausted { spent: Spent::Unit(Unit::Attempts) });
        }
        if !std::mem::take(&mut ready) {
            w.rec.emit(i, n - 1, Event::Ready)?;
        }
        match attempt(w, i, n, (told.as_deref(), heard.as_deref()), &mut failed)? {
            Next::Merged | Next::Ended => return Ok(()),
            Next::Retry(t) => {
                let t = nearest(&w.dir, i, t)?;
                keep_told(&w.dir, i, &t)?;
                heard = Some(heard.map_or_else(|| t.clone(), |h| h + "\n" + &t));
                told = Some(t);
            }
        }
        n += 1;
    }
}
