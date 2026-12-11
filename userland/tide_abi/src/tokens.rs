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
//! The reply to poll: where the request stands and the tokens it has made.

use crate::{Body, EndState, Reader, WireError, Writer};

/// Followed by `n_tokens` tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokensReply {
    pub request: u64,
    /// The wave that produced the last of these tokens.
    pub wave: u64,
    pub state: EndState,
    pub n_tokens: u32,
    /// The absolute position of the first of these tokens in the session.
    pub position: u64,
}

impl Body for TokensReply {
    const SIZE: usize = 32;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u64(self.request)?;
        w.u64(self.wave)?;
        w.u32(self.state as u32)?;
        w.u32(self.n_tokens)?;
        w.u64(self.position)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let t = TokensReply {
            request: r.u64()?,
            wave: r.u64()?,
            state: EndState::from_u32(r.u32()?)?,
            n_tokens: r.u32()?,
            position: r.u64()?,
        };
        if t.request == 0 {
            return Err(WireError::BadValue);
        }
        Ok(t)
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_tokens, 0]
    }
}
