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
//! The second judge of a change: the reviewer reading its diff, with any
//! failure of a tester extra tests as evidence it weighs. A review
//! that states no verdict at all, cut short or wandering, is asked once
//! more for the verdict alone; one that still states none is a rejection,
//! since nothing merges without an approval.

use agent_graph::event::Verdict;
use agent_graph::Role;

use super::error::ForgeError;
use super::extra::told;
use super::feed_steps::verdict as verdict_of;
use super::steps::{Step, Work};
use crate::agents::{reviewer, verdict};
use crate::engine::{Engine, Message};
use crate::tree::{unified, Change};

/// The reviewer named when the sealed tests are the only judge, as for a
/// proof, where the check of Lean is the review and the word of no model stands in
/// for it: a change whose sealed tests pass is approved as it is.
pub const SEALED_JUDGE: &str = "sealed";

const VERDICT_ONLY: &str =
    "Give your verdict alone now, as one line: VERDICT: APPROVE or VERDICT: REJECT.";

/// The reviewer verdict on a change, and its reason when it rejects.
pub fn review<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    change: &[Change],
    evidence: Option<&str>,
) -> Result<Step<(Verdict, Option<String>)>, ForgeError> {
    if w.cfg.models[Role::Reviewer as usize] == SEALED_JUDGE {
        verdict_of(w, (i, n), None, "the sealed tests are the only judge")?;
        return Ok(Step::Go((Verdict::Approve, None)));
    }
    let title = String::from_utf8_lossy(&w.graph.tasks[usize::from(i)].title).into_owned();
    let mut messages = reviewer(&w.prompt, &title, &w.proves(i), &unified(change), evidence);
    let Step::Go(answer) = w.ask(i, n, Role::Reviewer, &messages)? else { return Ok(Step::Ended) };
    let stated = match verdict(&answer) {
        Some(v) => Some(v),
        None => {
            messages.push(Message::assistant(&answer));
            messages.push(Message::user(VERDICT_ONLY));
            let Step::Go(again) = w.ask(i, n, Role::Reviewer, &messages)? else {
                return Ok(Step::Ended);
            };
            verdict(&again)
        }
    };
    let v = if stated == Some(true) { Verdict::Approve } else { Verdict::Reject };
    verdict_of(w, (i, n), Some(v), answer.trim())?;
    Ok(Step::Go(match stated {
        Some(true) => (Verdict::Approve, None),
        _ => {
            let mut why = format!("The reviewer rejected it: {}", answer.trim());
            if let Some(e) = evidence {
                why.push_str(&format!("\nA tester's extra tests failed:\n{e}"));
                told(w, i)?;
            }
            (Verdict::Reject, Some(why))
        }
    }))
}
