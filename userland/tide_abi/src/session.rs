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
//! put_prefix and its reply, and open_session.

use crate::{Body, KvBits, Mode, Priority, Reader, WireError, Writer};

/// Followed by `n_tokens` tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PutPrefix {
    pub model: u32,
    pub n_tokens: u32,
}

impl Body for PutPrefix {
    const SIZE: usize = 8;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(self.model)?;
        w.u32(self.n_tokens)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let p = PutPrefix { model: r.u32()?, n_tokens: r.u32()? };
        if p.model == 0 || p.n_tokens == 0 {
            return Err(WireError::BadValue);
        }
        Ok(p)
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_tokens, 0]
    }
}

/// The most source tokens one session holds over all its spans.
pub const SOURCE_TOKENS_MAX: usize = 1 << 20;

/// Followed by `n_tokens` tokens: a span the session copies drafts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PutSource {
    pub session: u64,
    pub n_tokens: u32,
}

impl Body for PutSource {
    const SIZE: usize = 16;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u64(self.session)?;
        w.u32(self.n_tokens)?;
        w.u32(0)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let p = PutSource { session: r.u64()?, n_tokens: r.u32()? };
        if r.u32()? != 0 || p.session == 0 || p.n_tokens == 0 {
            return Err(WireError::BadValue);
        }
        Ok(p)
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_tokens, 0]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefix {
    pub id: [u8; 32],
    pub kv_bytes: u64,
}

impl Body for Prefix {
    const SIZE: usize = 40;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.digest(&self.id)?;
        w.u64(self.kv_bytes)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        Ok(Prefix { id: r.digest()?, kv_bytes: r.u64()? })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenSession {
    pub model: u32,
    /// A draft model handle, or 0 for none.
    pub draft: u32,
    pub priority: Priority,
    pub mode: Mode,
    pub seed: u64,
    pub kv_bits: KvBits,
    /// Tokens the draft proposes per wave; 0 exactly when there is no draft.
    pub draft_k: u32,
    /// All zero for none.
    pub prefix: [u8; 32],
}

/// More drafted tokens than this cost more to check than they save.
const DRAFT_K_MAX: u32 = 16;

impl Body for OpenSession {
    const SIZE: usize = 64;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(self.model)?;
        w.u32(self.draft)?;
        w.u32(self.priority as u32)?;
        w.u32(self.mode as u32)?;
        w.u64(self.seed)?;
        w.u32(self.kv_bits as u32)?;
        w.u32(self.draft_k)?;
        w.digest(&self.prefix)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let s = OpenSession {
            model: r.u32()?,
            draft: r.u32()?,
            priority: Priority::from_u32(r.u32()?)?,
            mode: Mode::from_u32(r.u32()?)?,
            seed: r.u64()?,
            kv_bits: KvBits::from_u32(r.u32()?)?,
            draft_k: r.u32()?,
            prefix: r.digest()?,
        };
        let drafted = s.draft != 0;
        if s.model == 0 || drafted != (s.draft_k != 0) || s.draft_k > DRAFT_K_MAX {
            return Err(WireError::BadValue);
        }
        Ok(s)
    }
}
