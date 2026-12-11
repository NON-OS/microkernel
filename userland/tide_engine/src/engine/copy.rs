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
//! Copy drafts: a session holds spans of files its agent was granted, as
//! tokens (`put_source`), and each wave the last tokens of the context are
//! looked up in them; where they occur, the tokens that follow are proposed
//! as a draft model would be. The wave keeps a proposal only while it
//! equals the token the wave makes at that place, so the output is the same
//! with or without: a copy draft can only save waves. Code an agent edits
//! is mostly the file it was given, so long runs are copied at once.

use super::Engine;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use tide_abi::{errno, SOURCE_TOKENS_MAX};

/// Tokens of the context that must match before a copy is proposed.
const KEY: usize = 3;
/// The longest match looked for, and the most tokens proposed at once.
const LONGEST: usize = 32;
pub const COPY_MAX: usize = 32;

/// A session granted spans and where each run of KEY tokens occurs in
/// them: (span, the position after the run).
#[derive(Default)]
pub struct Sources {
    spans: Vec<Vec<u32>>,
    tokens: usize,
    at: BTreeMap<[u32; KEY], Vec<(u32, u32)>>,
}

impl Sources {
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    fn add(&mut self, span: &[u32]) -> Result<(), i32> {
        if self.tokens + span.len() > SOURCE_TOKENS_MAX {
            return Err(errno::E2BIG);
        }
        let s = self.spans.len() as u32;
        for (p, w) in span.windows(KEY).enumerate() {
            let key = [w[0], w[1], w[2]];
            self.at.entry(key).or_default().push((s, (p + KEY) as u32));
        }
        self.tokens += span.len();
        self.spans.push(span.to_vec());
        Ok(())
    }

    /// Up to `room` tokens following the longest occurrence of the
    /// context end in a span (the latest among equals); none if its last
    /// KEY tokens occur nowhere.
    pub fn follow(&self, context: &[u32], room: usize) -> Vec<u32> {
        let (Some(tail), true) = (context.len().checked_sub(KEY), room > 0) else {
            return Vec::new();
        };
        let key = [context[tail], context[tail + 1], context[tail + 2]];
        let Some(places) = self.at.get(&key) else { return Vec::new() };
        let matched = |&(s, p): &(u32, u32)| {
            let span = &self.spans[s as usize];
            let n = span[..p as usize].iter().rev().zip(context.iter().rev());
            n.take(LONGEST).take_while(|(a, b)| a == b).count()
        };
        let best = places.iter().copied().max_by_key(|place| (matched(place), place.0, place.1));
        best.map_or_else(Vec::new, |(s, p)| {
            let span = &self.spans[s as usize];
            span[p as usize..].iter().take(room).copied().collect()
        })
    }
}

impl Engine {
    /// Adds a granted span to the sources of the session.
    pub fn put_source(&mut self, session: u64, span: &[u32]) -> Result<(), i32> {
        let n_vocab = self.cfg.n_vocab as u32;
        if span.is_empty() || span.iter().any(|t| *t >= n_vocab) {
            return Err(errno::EINVAL);
        }
        self.session_mut(session)?.sources.add(span)
    }

    /// Proposals copied from their sources for the sessions in `chosen`
    /// whose draft model proposed nothing, within each row allowance.
    pub(super) fn propose_copies(&mut self, chosen: &[(usize, usize)]) {
        let n_ctx = self.cfg.n_ctx;
        for &(i, cap) in chosen {
            let s = &mut self.sessions[i];
            if cap == 0 || s.sources.is_empty() || !s.draft.proposed.is_empty() {
                continue;
            }
            let Some(r) = s.request.as_ref().filter(|r| r.running()) else { continue };
            let wanted = (r.max_new as usize).saturating_sub(r.produced.len() + 1);
            let room = cap.min(COPY_MAX).min(wanted).min(n_ctx.saturating_sub(s.context.len() + 1));
            s.draft.proposed = s.sources.follow(&s.context, room);
        }
    }
}
