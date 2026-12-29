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
//! The host runs the waves between messages: for every model, sessions
//! with work are woken, the interactive lane steps, then a wave runs.

use super::{Host, Service};
use crate::engine::agents::AGENT_KIND;
use crate::engine::events::WAVE_KIND;
use crate::engine::stats::{KIND, SOURCE};
use crate::tide::IoError;

/// How often the stats of each model go to the event log.
const STATS_EVERY_MS: u64 = 1000;

impl Service {
    /// One wave on every model, of at most `width` sessions each beyond
    /// those that always ride, each wave logged as it ends, and each
    /// model agents and stats logged once a window has passed. Returns the tokens made.
    pub fn step(&mut self, host: &mut dyn Host, width: usize) -> Result<usize, IoError> {
        // A session whose opener is gone rides no wave: a request left
        // running by a process that was stopped ends here, unasked.
        self.reap(host);
        let mut made = 0;
        for m in self.models.iter_mut() {
            let begun = host.now_ms();
            m.engine.wake_busy(host.vault()).map_err(|_| IoError::Device)?;
            let (runner, draft) = host.runners(m.handle, m.draft);
            let Some(runner) = runner else { continue };
            made += m.engine.step_interactive(runner, None)?;
            // The runners borrow the host until the waves end; the waves'
            // records go to its log after.
            let lane = m.engine.take_wave();
            made += m.engine.step(runner, draft, width)?;
            for w in [lane, m.engine.take_wave()].into_iter().flatten() {
                host.log(WAVE_KIND, SOURCE, &w.body());
            }
            let now = host.now_ms();
            m.meter.busy(now.saturating_sub(begun));
            if m.meter.age(now) >= STATS_EVERY_MS {
                for agent in m.seen.window(&m.engine, m.meter.age(now)) {
                    host.log(AGENT_KIND, SOURCE, &agent.body());
                }
                let (name, mib) = host.describe(m.handle);
                let body = m.meter.sample(now, &m.engine, mib, name).body();
                host.log(KIND, SOURCE, &body);
            }
        }
        Ok(made)
    }

    /// Whether any session on any model has work.
    pub fn busy(&self) -> bool {
        self.models.iter().any(|m| m.engine.status(0).sessions_active > 0)
    }
}
