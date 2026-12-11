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
//! Tide, the turbines of the power plant (`engine_wave`, `engine_replay`,
//! `engine_agent`): the waves the engine ran and the tokens they made, the
//! jury re-runs of its records and how many matched, and each agent
//! session as the engine last saw it.

use nonos_eventlog::{EngineAgent, EngineReplay, EngineWave};

use super::landmarks::{Session, SESSIONS_KEPT};
use super::City;

impl City {
    pub(crate) fn engine_wave(&mut self, t: u64, e: &EngineWave) {
        let tide = &mut self.power.tide;
        tide.waves += 1;
        tide.tokens += e.tokens as u64;
        tide.last_wave = tide.last_wave.max(e.wave);
        tide.t_ms = t;
    }

    pub(crate) fn engine_replay(&mut self, e: &EngineReplay) {
        let tide = &mut self.power.tide;
        tide.replayed += 1;
        tide.matched += e.matched as u32;
    }

    /// A session the engine names is kept as it was last seen; past
    /// `SESSIONS_KEPT`, the one heard from longest ago gives way.
    pub(crate) fn engine_agent(&mut self, t: u64, e: &EngineAgent) {
        let sessions = &mut self.power.tide.sessions;
        if !sessions.contains_key(&e.session) && sessions.len() >= SESSIONS_KEPT {
            let oldest = sessions.iter().min_by_key(|(_, s)| s.t_ms).map(|(k, _)| *k);
            if let Some(k) = oldest {
                sessions.remove(&k);
            }
        }
        let s = Session {
            t_ms: t,
            produced: e.produced,
            tokens_per_s_milli: e.tokens_per_s_milli,
            priority: e.priority,
            state: e.state,
        };
        sessions.insert(e.session, s);
    }
}
