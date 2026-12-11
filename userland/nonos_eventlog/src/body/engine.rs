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
