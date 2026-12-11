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
//! The load of the local model engine, sampled.

use alloc::vec::Vec;

use crate::bytes::{Cursor, Put};
use crate::error::LogError;

/// One sample of the engine running `model`. `load_permille` is the share of
/// the compute it may use that it is using, 1000 meaning maxed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineStats<'a> {
    pub load_permille: u16,
    pub tokens_per_s_milli: u32,
    pub ctx_used: u32,
    pub ctx_max: u32,
    pub mem_mib: u32,
    pub model: &'a str,
}

impl<'a> EngineStats<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u16(self.load_permille).u32(self.tokens_per_s_milli);
        p.u32(self.ctx_used).u32(self.ctx_max).u32(self.mem_mib).text(self.model);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<EngineStats<'a>, LogError> {
        let s = EngineStats {
            load_permille: c.u16()?,
            tokens_per_s_milli: c.u32()?,
            ctx_used: c.u32()?,
            ctx_max: c.u32()?,
            mem_mib: c.u32()?,
            model: c.text()?,
        };
        if s.load_permille > 1000 {
            return Err(LogError::BadValue);
        }
        Ok(s)
    }
}

/// One wave the engine ran: its number since the engine started, the
/// sessions that rode it, the rows it computed and the tokens it made.
/// Tokens over waves is the tokens per wave a Tide gate measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineWave {
    pub wave: u64,
    pub sessions: u32,
    pub rows: u32,
    pub tokens: u32,
}

impl EngineWave {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u64(self.wave).u32(self.sessions).u32(self.rows).u32(self.tokens);
    }

    pub fn decode(c: &mut Cursor<'_>) -> Result<EngineWave, LogError> {
        Ok(EngineWave { wave: c.u64()?, sessions: c.u32()?, rows: c.u32()?, tokens: c.u32()? })
    }
}

/// An inference record re-run by the engine (proof by re-execution): the
/// record digest, the CPU class and kernel set that re-ran it, its
/// output length, and whether every token matched; `first_diverging`
/// is the first token that did not, or `tokens` when all did. Matched
/// re-runs over all re-runs is the determinism rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineReplay {
    pub record: [u8; 32],
    pub cpu_class: u32,
    pub kernel_set: u32,
    pub tokens: u32,
    pub matched: bool,
    pub first_diverging: u32,
}

impl EngineReplay {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.bytes(&self.record).u32(self.cpu_class).u32(self.kernel_set).u32(self.tokens);
        p.u8(self.matched as u8).u32(self.first_diverging);
    }

    /// A replay that says it matched must name no earlier divergence, and
    /// no divergence lies past the end of the output.
    pub fn decode(c: &mut Cursor<'_>) -> Result<EngineReplay, LogError> {
        let r = EngineReplay {
            record: c.array()?,
            cpu_class: c.u32()?,
            kernel_set: c.u32()?,
            tokens: c.u32()?,
            matched: super::flag::decode_flag(c.u8()?)?,
            first_diverging: c.u32()?,
        };
        if r.first_diverging > r.tokens || r.matched != (r.first_diverging == r.tokens) {
            return Err(LogError::BadValue);
        }
        Ok(r)
    }
}
