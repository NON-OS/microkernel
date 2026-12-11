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
//! submit and poll.

use crate::{Body, Reader, WireError, Writer};

/// 1.0 in the Q16 fixed point temperature and top_p are carried in.
const Q16_ONE: u32 = 1 << 16;

/// Followed by `n_input` input tokens, then `n_stop` stop tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Submit {
    pub session: u64,
    pub max_new: u32,
    pub n_input: u32,
    pub n_stop: u32,
    /// Q16; 0 is greedy.
    pub temperature_16: u32,
    /// 0 keeps every candidate.
    pub top_k: u32,
    /// Q16, in 1..=1.0.
    pub top_p_16: u32,
}

impl Body for Submit {
    const SIZE: usize = 32;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u64(self.session)?;
        w.u32(self.max_new)?;
        w.u32(self.n_input)?;
        w.u32(self.n_stop)?;
        w.u32(self.temperature_16)?;
        w.u32(self.top_k)?;
        w.u32(self.top_p_16)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let s = Submit {
            session: r.u64()?,
            max_new: r.u32()?,
            n_input: r.u32()?,
            n_stop: r.u32()?,
            temperature_16: r.u32()?,
            top_k: r.u32()?,
            top_p_16: r.u32()?,
        };
        let top_p_ok = s.top_p_16 != 0 && s.top_p_16 <= Q16_ONE;
        if s.session == 0 || !top_p_ok || (s.n_input == 0 && s.max_new == 0) {
            return Err(WireError::BadValue);
        }
        Ok(s)
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_input, self.n_stop]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Poll {
    pub session: u64,
    pub max_tokens: u32,
    /// 0 looks once and does not wait.
    pub timeout_ms: u32,
}

impl Body for Poll {
    const SIZE: usize = 16;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u64(self.session)?;
        w.u32(self.max_tokens)?;
        w.u32(self.timeout_ms)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let p = Poll { session: r.u64()?, max_tokens: r.u32()?, timeout_ms: r.u32()? };
        if p.session == 0 {
            return Err(WireError::BadValue);
        }
        Ok(p)
    }
}
