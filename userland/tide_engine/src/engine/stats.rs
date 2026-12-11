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
//! The record of the engine in the NONOS event log: NEVL kind `engine_stats`,
//! from the engine source, whose body abi/event_log.toml fixes as
//! load_permille u16, tokens_per_s_milli u32, ctx_used u32, ctx_max u32,
//! mem_mib u32, model text (u16 length, then UTF-8), little-endian, no
//! padding. The log itself, its framing and its chain, is that of the event log.

use super::Engine;
use alloc::string::String;
use alloc::vec::Vec;

pub const KIND: u16 = 0x0401;
pub const SOURCE: u16 = 4;
/// The limit of the log on a text field, in bytes.
const MAX_TEXT: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineStats {
    pub load_permille: u16,
    pub tokens_per_s_milli: u32,
    pub ctx_used: u32,
    pub ctx_max: u32,
    pub mem_mib: u32,
    pub model: String,
}

impl EngineStats {
    /// The body of the record. A name past the text limit of the log is cut at the
    /// last whole character that fits.
    pub fn body(&self) -> Vec<u8> {
        let mut cut = self.model.len().min(MAX_TEXT);
        while !self.model.is_char_boundary(cut) {
            cut -= 1;
        }
        let mut b = Vec::with_capacity(20 + cut);
        b.extend_from_slice(&self.load_permille.to_le_bytes());
        b.extend_from_slice(&self.tokens_per_s_milli.to_le_bytes());
        b.extend_from_slice(&self.ctx_used.to_le_bytes());
        b.extend_from_slice(&self.ctx_max.to_le_bytes());
        b.extend_from_slice(&self.mem_mib.to_le_bytes());
        b.extend_from_slice(&(cut as u16).to_le_bytes());
        b.extend_from_slice(&self.model.as_bytes()[..cut]);
        b
    }
}

/// Stats over a window of the clock of the host: the share of it the engine
/// spent running waves, and the tokens it made per second.
pub struct Meter {
    since_ms: u64,
    busy_ms: u64,
    tokens_at: u64,
}

impl Meter {
    pub fn new(now_ms: u64, e: &Engine) -> Meter {
        Meter { since_ms: now_ms, busy_ms: 0, tokens_at: e.tokens }
    }

    /// Time the engine spent running waves.
    pub fn busy(&mut self, ms: u64) {
        self.busy_ms += ms;
    }

    /// Milliseconds since the window opened.
    pub fn age(&self, now_ms: u64) -> u64 {
        now_ms.saturating_sub(self.since_ms)
    }

    /// The stats of the window; a new window opens at `now_ms`.
    pub fn sample(&mut self, now_ms: u64, e: &Engine, mem_mib: u32, model: &str) -> EngineStats {
        let ms = self.age(now_ms);
        let made = e.tokens - self.tokens_at;
        let (load, rate) = match ms {
            0 => (0, 0),
            _ => ((self.busy_ms * 1000 / ms).min(1000), made * 1_000_000 / ms),
        };
        *self = Meter::new(now_ms, e);
        let alive = e.sessions.len() as u64;
        let held: u64 = e.sessions.iter().map(|s| s.context.len() as u64).sum();
        EngineStats {
            load_permille: load as u16,
            tokens_per_s_milli: rate.min(u32::MAX as u64) as u32,
            ctx_used: held.min(u32::MAX as u64) as u32,
            ctx_max: (alive * e.cfg.n_ctx as u64).min(u32::MAX as u64) as u32,
            mem_mib,
            model: String::from(model),
        }
    }
}
