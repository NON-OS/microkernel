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
//! Each agent tokens per second over a stats window, from what it had
//! made when the window before it closed.

use super::agents::{Agent, State, AGENTS_MAX};
use super::Engine;
use alloc::vec::Vec;
use tide_abi::Priority;

/// What each agent had made when the last window closed.
#[derive(Default)]
pub struct Seen {
    produced: Vec<(u64, u64, u32)>,
}

impl Seen {
    /// The engine agents over a window of `ms`, at most AGENTS_MAX; a
    /// request new since the last window counts all it made.
    pub fn window(&mut self, e: &Engine, ms: u64) -> Vec<Agent> {
        let mut all = Vec::with_capacity(e.sessions.len().min(AGENTS_MAX));
        let mut now = Vec::with_capacity(e.sessions.len());
        for s in &e.sessions {
            let (request, produced, last_wave) = s
                .request
                .as_ref()
                .map_or((0, 0, 0), |r| (r.id, r.produced.len() as u32, r.last_wave));
            let before =
                self.produced.iter().find(|p| p.0 == s.id && p.1 == request).map_or(0, |p| p.2);
            let made = u64::from(produced.saturating_sub(before));
            let rate = (made * 1_000_000).checked_div(ms).unwrap_or(0).min(u64::from(u32::MAX));
            let state = match (s.asleep, s.busy()) {
                (true, _) => State::Asleep,
                (false, true) => State::Running,
                (false, false) => State::Idle,
            };
            let priority = match s.spec.priority {
                Priority::Interactive => 0,
                Priority::Wave => 1,
                Priority::Background => 2,
            };
            now.push((s.id, request, produced));
            all.push(Agent {
                wave: e.waves,
                session: s.id,
                request,
                produced,
                last_wave,
                tokens_per_s_milli: rate as u32,
                priority,
                state,
            });
        }
        self.produced = now;
        all.sort_unstable_by_key(|a| a.session);
        all.truncate(AGENTS_MAX);
        all
    }
}
