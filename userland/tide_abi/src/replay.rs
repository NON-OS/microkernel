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
//! replay: the call of a jury. An inference record (head, context, output) goes
//! to an open model, which re-runs it in a fresh deterministic session and
//! answers whether its output came again, token for token, or the first
//! token that did not: proof by re-execution, never a zero-knowledge proof.

use crate::{Body, Reader, RecordHead, WireError, Writer};

/// The model to re-run on, and the head of the record; its context and output
/// follow as the two token arrays of the call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayCall {
    pub model: u64,
    pub head: RecordHead,
}

impl Body for ReplayCall {
    const SIZE: usize = 8 + RecordHead::SIZE;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u64(self.model)?;
        self.head.put(w)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let model = r.u64()?;
        if model == 0 {
            return Err(WireError::BadValue);
        }
        Ok(ReplayCall { model, head: RecordHead::get(r)? })
    }

    fn tails(&self) -> [u32; 2] {
        self.head.tails()
    }
}

/// The verdict: `matched`, and `first_diverging`, the first output token
/// the re-run gave otherwise, or `tokens`, the length of the output, when none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayVerdict {
    pub matched: bool,
    pub first_diverging: u32,
    pub tokens: u32,
}

impl Body for ReplayVerdict {
    const SIZE: usize = 16;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        for v in [self.matched as u32, self.first_diverging, self.tokens, 0] {
            w.u32(v)?;
        }
        Ok(())
    }

    /// Refuses a verdict that contradicts itself.
    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let (matched, first_diverging, tokens, reserved) = (r.u32()?, r.u32()?, r.u32()?, r.u32()?);
        let v = ReplayVerdict { matched: matched == 1, first_diverging, tokens };
        if matched > 1
            || reserved != 0
            || first_diverging > tokens
            || v.matched != (first_diverging == tokens)
        {
            return Err(WireError::BadValue);
        }
        Ok(v)
    }
}
