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

//! The agent feed records of the steps of an attempt: its start, each file
//! written or refused, each test run, the review and the merge.

use agent_graph::event::{Event, Verdict};
use agent_graph::Role;

use super::error::ForgeError;
use super::feed::{cut, CODER};
use super::steps::Work;
use crate::check::Outcome;
use crate::engine::Engine;
use crate::nevl::{built, Feed};
use crate::tree::{counts, Change};

/// The `attempt` event of task `i` attempt `n`, and its feed record.
pub fn started<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    base: [u8; 32],
) -> Result<(), ForgeError> {
    let box_hash = w.rec.project().boxes[usize::from(i)];
    w.rec.emit(i, n, Event::Attempt { base, box_hash })?;
    w.rec.feed(&Feed::Attempt { task: u32::from(i), agent: CODER, attempt: n, base })
}

/// The `merged` event of `change` as the green tree `tree`, and its feed record.
pub fn landed<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    change: &[Change],
    diff: [u8; 32],
    tree: [u8; 32],
) -> Result<(), ForgeError> {
    w.rec.emit(i, n, Event::Merged { tree })?;
    let files = u16::try_from(change.len()).unwrap_or(u16::MAX);
    let (added, removed) = (change.iter().map(counts))
        .fold((0u32, 0u32), |(a, r), (x, y)| (a.saturating_add(x), r.saturating_add(y)));
    let (task, attempt) = (u32::from(i), n);
    w.rec.feed(&Feed::Landed { task, agent: CODER, attempt, files, added, removed, diff, tree })
}

/// The reviewer verdict, or none when the sealed tests are the only judge,
/// with the first line of its reason.
pub fn verdict<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    v: Option<Verdict>,
    why: &str,
) -> Result<(), ForgeError> {
    let verdict = match v {
        Some(Verdict::Approve) => 0,
        Some(Verdict::Reject) => 1,
        None => 2,
    };
    let reason = cut(why.lines().next().unwrap_or("")).to_string();
    let (task, agent) = (u32::from(i), Role::Reviewer as u16);
    w.rec.feed(&Feed::Review { task, agent, attempt: n, verdict, reason })
}

/// Each test file run in the box for task `i` attempt `n`, and its build
/// before it ran.
pub fn cases<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    sealed: bool,
    outs: &[Outcome],
) -> Result<(), ForgeError> {
    for o in outs {
        if let Some(b) = &o.build {
            built(w.rec.nevl(), u32::from(i), b)?;
        }
        let result = match (o.ran, o.passed) {
            (false, _) => 2,
            (true, p) => u8::from(p),
        };
        let name = cut(&o.path).to_string();
        let (task, duration_ms) = (u32::from(i), o.ms);
        w.rec.feed(&Feed::TestCase { task, attempt: n, sealed, result, duration_ms, name })?;
    }
    Ok(())
}

/// What an agent writes, or was refused, at `path`: `refused` names why.
pub fn wrote<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    path: &str,
    refused: Option<(u8, &str)>,
) -> Result<(), ForgeError> {
    let (task, agent, path) = (u32::from(i), CODER, cut(path).to_string());
    w.rec.feed(&match refused {
        None => Feed::Writing { task, agent, attempt: n, path },
        Some((what, why)) => {
            Feed::Refused { task, agent, attempt: n, what, path, reason: why.to_string() }
        }
    })
}
