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
//! Shared prefixes: a token prefix many sessions start from, run through
//! the model once, its cache kept and read by every session opened on it.

use super::runner::Runner;
use super::Engine;
use crate::forward::Row;
use crate::kv::KvCache;
use alloc::sync::Arc;
use alloc::vec::Vec;
use tide_abi::{errno, prefix_id, KvBits};

pub struct Prefix {
    pub id: [u8; 32],
    pub tokens: Vec<u32>,
    pub cache: Arc<KvCache>,
}

impl Engine {
    /// Runs `tokens` through the model into a cache of `bits` and keeps it
    /// under the id the ABI defines; the same tokens at the same width are
    /// the same prefix, run once. Returns the id and the bytes its cache
    /// holds.
    pub fn put_prefix(
        &mut self,
        runner: &mut dyn Runner,
        tokens: &[u32],
        bits: KvBits,
    ) -> Result<([u8; 32], u64), i32> {
        let id = prefix_id(&self.base.model_sha256, tokens.iter().copied());
        if let Some(p) = self.prefixes.iter().find(|p| p.id == id && p.cache.format.bits == bits) {
            return Ok((id, p.cache.bytes() as u64));
        }
        if tokens.is_empty()
            || tokens.len() >= self.cfg.n_ctx
            || tokens.iter().any(|t| *t as usize >= self.cfg.n_vocab)
        {
            return Err(errno::EINVAL);
        }
        let mut cache = [KvCache::for_model(&self.cfg, bits).ok_or(errno::EINVAL)?];
        let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
        runner.run(&rows, tokens, &mut cache, &[]).map_err(|_| errno::EIO)?;
        let [cache] = cache;
        let bytes = cache.bytes() as u64;
        self.prefixes.push(Prefix { id, tokens: tokens.to_vec(), cache: Arc::new(cache) });
        Ok((id, bytes))
    }

    /// The tokens of a prefix kept at any width.
    pub fn prefix_tokens(&self, id: &[u8; 32]) -> Option<Vec<u32>> {
        self.prefixes.iter().find(|p| p.id == *id).map(|p| p.tokens.clone())
    }
}
