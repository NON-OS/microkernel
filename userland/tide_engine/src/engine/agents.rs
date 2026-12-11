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
//! The agents of the engine in the NONOS event log, NEVL kind `engine_agent`
//! (abi/event_log.toml): once a stats window, beside `engine_stats`, one
//! record for each session alive, with the wave the window ended at, its
//! request, the tokens that request has made, the wave that made its
//! latest, its tokens per second over the window, its priority and whether
//! it is running, idle or asleep. At most AGENTS_MAX a window, the lowest
//! sessions first, so the feed is bounded by the window.

use super::Engine;
use alloc::vec::Vec;
use tide_abi::Priority;

pub const AGENT_KIND: u16 = 0x0404;
/// Records one window writes for one model: the agents of the largest class.
pub const AGENTS_MAX: usize = 128;
/// The bytes of a record.
const BODY: usize = 42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle = 0,
    Running = 1,
    Asleep = 2,
}

/// One agent at the end of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agent {
    /// The wave the window ended at.
    pub wave: u64,
    pub session: u64,
    /// Its latest request, 0 if none.
    pub request: u64,
    /// Tokens the request has made.
    pub produced: u32,
    /// The wave that made its latest token.
    pub last_wave: u64,
    pub tokens_per_s_milli: u32,
    /// 0 interactive, 1 wave, 2 background.
    pub priority: u8,
    pub state: State,
}

impl Agent {
    /// The fields in order, little-endian, no padding.
    pub fn body(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(BODY);
        for v in [self.wave, self.session, self.request] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&self.produced.to_le_bytes());
        b.extend_from_slice(&self.last_wave.to_le_bytes());
        b.extend_from_slice(&self.tokens_per_s_milli.to_le_bytes());
        b.extend_from_slice(&[self.priority, self.state as u8]);
        b
    }

    /// A body read back; None unless it is exactly one record in range.
    pub fn parse(b: &[u8]) -> Option<Agent> {
        if b.len() != BODY {
            return None;
        }
        let u64_at = |at: usize| u64::from_le_bytes(b[at..at + 8].try_into().unwrap_or([0; 8]));
        let u32_at = |at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap_or([0; 4]));
        let state = match b[41] {
            0 => State::Idle,
            1 => State::Running,
            2 => State::Asleep,
            _ => return None,
        };
        (b[40] <= 2).then_some(Agent {
            wave: u64_at(0),
            session: u64_at(8),
            request: u64_at(16),
            produced: u32_at(24),
            last_wave: u64_at(28),
            tokens_per_s_milli: u32_at(36),
            priority: b[40],
            state,
        })
    }
}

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
