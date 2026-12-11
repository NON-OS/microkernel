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

//! What ends an attempt before its tests: a change of nothing, or one the
//! task already failed with from the same base, which the loop guard counts.

use agent_graph::event::{Event, Spent, Why};
use agent_graph::rules::{loop_ended, repeats};

use super::applied::Applied;
use super::error::ForgeError;
use super::steps::Work;
use crate::agents::AGAIN;
use crate::engine::Engine;
use crate::tree::Change;

/// How an attempt ended.
pub enum Next {
    Merged,
    /// Rewound, with what the next attempt should be told.
    Retry(String),
    /// The task has ended `exhausted`.
    Ended,
}

/// The diffs of the failed attempts of the task, each with the base it was made on.
pub type Failed = Vec<([u8; 32], [u8; 32])>;

/// The end of an attempt that changed nothing or repeated a failure, if it
/// is one; `before` is what the attempt was told of the failure it repeated.
pub fn guard<E: Engine>(
    w: &mut Work<E>,
    (i, n, base): (u16, u16, [u8; 32]),
    change: &[Change],
    diff: [u8; 32],
    applied: &Applied,
    failed: &Failed,
    before: Option<&str>,
) -> Result<Option<Next>, ForgeError> {
    if change.is_empty() {
        let said = applied.outside() + &applied.told();
        let why = if applied.refused.is_empty() { Why::Stuck } else { Why::Outside };
        let mut told = match said.is_empty() {
            true => "You wrote no file. Answer with FILE: or EDIT: blocks.".to_string(),
            false => said,
        };
        // The attempt before changed nothing too: the same empty change
        // again, a repeat like any other, so the next is asked warmer or of
        // the larger coder, and the loop guard ends a task that keeps on.
        // Edits that each ask for the lines they search, after a failure,
        // offer the code that failed again: a repeat as well.
        let twice = before.is_some_and(|b| b.contains(STANDS));
        let echoed = before.is_some() && !applied.same.is_empty() && applied.missed.is_empty();
        if twice || echoed {
            w.rec.emit(i, n, Event::Repeat { diff })?;
            if loop_ended(w.rec.project().runs[usize::from(i)].repeats) {
                w.rec.emit(i, n, Event::Exhausted { spent: Spent::Loop })?;
                return Ok(Some(Next::Ended));
            }
        }
        if twice {
            told.push_str(AGAIN);
        }
        return rewind(w, (i, n, base), why, told + &standing(before)).map(Some);
    }
    let (bases, diffs): (Vec<[u8; 32]>, Vec<[u8; 32]>) = failed.iter().copied().unzip();
    if !repeats(&bases, &diffs, &base, &diff) {
        return Ok(None);
    }
    w.rec.emit(i, n, Event::Repeat { diff })?;
    if loop_ended(w.rec.project().runs[usize::from(i)].repeats) {
        w.rec.emit(i, n, Event::Exhausted { spent: Spent::Loop })?;
        return Ok(Some(Next::Ended));
    }
    let mut told = applied.told()
        + "You made the same change as an attempt that failed. Try another way: \
           write the files again from the start, not from the code that failed.";
    if let Some(before) = before {
        let failure = crate::agents::without_written(before);
        told.push_str(&format!("\n\nThat attempt failed so:\n{failure}"));
    }
    rewind(w, (i, n, base), Why::Stuck, told).map(Some)
}

/// Puts the task back to its base and says what the next attempt is told.
pub fn rewind<E: Engine>(
    w: &mut Work<E>,
    (i, n, base): (u16, u16, [u8; 32]),
    why: Why,
    told: String,
) -> Result<Next, ForgeError> {
    w.rec.emit(i, n, Event::Rewound { tree: base, why })?;
    Ok(Next::Retry(told))
}

/// The line that opens what an attempt that changed nothing passes on.
const STANDS: &str = "\n\nWhat the attempt before was told still stands:\n";

/// What an attempt that changed nothing was itself told, for the next
/// attempt: the failure it was to fix is still the one to fix. What was
/// passed on once is passed on as it was, not wrapped again.
fn standing(before: Option<&str>) -> String {
    let Some(before) = before else { return String::new() };
    let first = before.split_once(STANDS).map_or(before, |(_, first)| first);
    format!("{STANDS}{first}")
}
