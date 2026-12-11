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
//! One of the agents of the engine at the end of a stats window, `engine_agent`:
//! the wave the window ended at, the session, its request, the tokens the
//! request has made, the wave that made its latest, its tokens a second
//! over the window, its priority and its state.

use alloc::vec::Vec;

use crate::bytes::{Cursor, Put};
use crate::error::LogError;

/// `priority` is 0 interactive, 1 wave, 2 background; `state` 0 idle, 1
/// running, 2 asleep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineAgent {
    pub wave: u64,
    pub session: u64,
    pub request: u64,
    pub produced: u32,
    pub last_wave: u64,
    pub tokens_per_s_milli: u32,
    pub priority: u8,
    pub state: u8,
}

impl EngineAgent {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u64(self.wave).u64(self.session).u64(self.request).u32(self.produced);
        p.u64(self.last_wave).u32(self.tokens_per_s_milli).u8(self.priority).u8(self.state);
    }

    /// A priority or state past its last value is refused.
    pub fn decode(c: &mut Cursor<'_>) -> Result<EngineAgent, LogError> {
        let a = EngineAgent {
            wave: c.u64()?,
            session: c.u64()?,
            request: c.u64()?,
            produced: c.u32()?,
            last_wave: c.u64()?,
            tokens_per_s_milli: c.u32()?,
            priority: c.u8()?,
            state: c.u8()?,
        };
        if a.priority > 2 || a.state > 2 {
            return Err(LogError::BadValue);
        }
        Ok(a)
    }
}
