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
//! Prefixes made from what the engine already ran. A session that ends
//! can leave the head of its context as a prefix, copied flat, and a kept
//! prefix can give its own head as a shorter one, read where it is, so a
//! prompt that starts like an earlier one reads the positions they share
//! and runs only the rest. No position is run again to make either.

use super::{Engine, Prefix};
use crate::kv::KvCache;
use alloc::sync::Arc;
use alloc::vec::Vec;
use tide_abi::{errno, prefix_id, KvBits};

impl Engine {
    /// Closes `session` and keeps the first `len` tokens of its context,
    /// all in its cache, as a prefix of its own: copied, so the kept prefix
    /// holds no prefix the session was opened on. A session with a request running or
    /// asleep is not closed (`EBUSY`).
    pub fn keep_prefix(&mut self, session: u64, len: usize) -> Result<[u8; 32], i32> {
        let s = self.sessions.iter().find(|s| s.id == session).ok_or(errno::ENOENT)?;
        if s.busy() || s.asleep {
            return Err(errno::EBUSY);
        }
        let slot = s.slot;
        if len == 0 || len > s.cached.min(self.kvs[slot].len()) {
            return Err(errno::EINVAL);
        }
        let tokens = s.context[..len].to_vec();
        let cache = self.kvs[slot].flat(len);
        self.close_session(session)?;
        Ok(self.kept(tokens, cache))
    }

    /// Keeps the first `len` tokens of the prefix `id` at `bits` as a
    /// prefix of their own, read from the cache of the longer one.
    pub fn head_prefix(
        &mut self,
        id: &[u8; 32],
        bits: KvBits,
        len: usize,
    ) -> Result<[u8; 32], i32> {
        let mut kept = self.prefixes.iter().filter(|p| p.id == *id);
        let p = kept.find(|p| p.cache.format.bits == bits).ok_or(errno::ENOENT)?;
        if len == 0 || len > p.tokens.len() {
            return Err(errno::EINVAL);
        }
        let (tokens, cache) = (p.tokens[..len].to_vec(), KvCache::head(Arc::clone(&p.cache), len));
        Ok(self.kept(tokens, cache))
    }

    /// Drops the prefix `id` at every width. Positions a session or a
    /// head still reads stay until those are gone; a prefix a session was
    /// opened on is not dropped (`EBUSY`).
    pub fn forget_prefix(&mut self, id: &[u8; 32]) -> Result<(), i32> {
        if self.sessions.iter().any(|s| s.spec.prefix == *id) {
            return Err(errno::EBUSY);
        }
        let before = self.prefixes.len();
        self.prefixes.retain(|p| p.id != *id);
        match self.prefixes.len() < before {
            true => Ok(()),
            false => Err(errno::ENOENT),
        }
    }

    /// The ids of the prefixes kept, oldest first, each once.
    pub fn prefix_ids(&self) -> Vec<[u8; 32]> {
        let mut ids: Vec<[u8; 32]> = Vec::new();
        for p in &self.prefixes {
            if !ids.contains(&p.id) {
                ids.push(p.id);
            }
        }
        ids
    }

    fn kept(&mut self, tokens: Vec<u32>, cache: KvCache) -> [u8; 32] {
        let id = prefix_id(&self.base.model_sha256, tokens.iter().copied());
        let bits = cache.format.bits;
        if !self.prefixes.iter().any(|p| p.id == id && p.cache.format.bits == bits) {
            self.prefixes.push(Prefix { id, tokens, cache: Arc::new(cache) });
        }
        id
    }
}
