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

//! The agent feed the loop writes as it works (abi/event_log_agents.md): a
//! the words of the model as they come and what a task has spent.

use agent_graph::{Role, Unit};

use super::error::ForgeError;
use super::steps::Work;
use crate::engine::Engine;
use crate::nevl::{Feed, MAX_TEXT};

/// The agent of the coder: the agents of each run are its four roles, numbered as
/// `Role::ALL` orders them.
pub const CODER: u16 = Role::Coder as u16;

/// The answer of a model for task `i` attempt `n`, in batches the city can draw
/// as they come: each at most the length of a text, cut on a character.
pub fn said<E: Engine>(
    w: &mut Work<E>,
    (i, n, role): (u16, u16, Role),
    session: u64,
    text: &str,
) -> Result<(), ForgeError> {
    let mut parts = Vec::new();
    let mut rest = text;
    while !rest.is_empty() || parts.is_empty() {
        let part = cut(rest);
        parts.push(part);
        rest = &rest[part.len()..];
    }
    let last = parts.len() - 1;
    for (k, part) in parts.into_iter().enumerate() {
        w.rec.feed(&Feed::Tokens {
            task: u32::from(i),
            agent: role as u16,
            role: role as u8,
            attempt: n,
            session,
            first: k == 0,
            last: k == last,
            text: part.to_string(),
        })?;
    }
    Ok(())
}

/// What task `i` has spent so far.
pub fn spend<E: Engine>(w: &mut Work<E>, i: u16) -> Result<(), ForgeError> {
    let used = w.rec.project().runs[usize::from(i)].used;
    w.rec.feed(&Feed::Spend {
        task: u32::from(i),
        agent: CODER,
        tokens: used.get(Unit::Tokens),
        wall_ms: used.get(Unit::Wall),
        nox: u128::from(used.get(Unit::Nox)),
    })
}

/// The start of `text` that fits the text of a feed record, cut on a character.
pub fn cut(text: &str) -> &str {
    let mut end = text.len().min(MAX_TEXT);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
