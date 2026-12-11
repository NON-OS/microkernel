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
//! Opening and closing sessions: a cache of the width of the session, on its
//! shared prefix when it names one, in a slot a closed session left free.

use super::{Draft, Engine, Session, SessionSpec};
use crate::kv::KvCache;
use alloc::sync::Arc;
use alloc::vec::Vec;
use tide_abi::errno;

impl Engine {
    pub fn open_session(&mut self, spec: SessionSpec) -> Result<u64, i32> {
        let (cache, context) = if spec.prefix == [0; 32] {
            (KvCache::for_model(&self.cfg, spec.kv_bits).ok_or(errno::EINVAL)?, Vec::new())
        } else {
            let mut kept = self.prefixes.iter().filter(|p| p.id == spec.prefix).peekable();
            kept.peek().ok_or(errno::ENOENT)?;
            // Kept at another width only: put_prefix at this one first.
            let p = kept.find(|p| p.cache.format.bits == spec.kv_bits).ok_or(errno::EINVAL)?;
            (KvCache::on(Arc::clone(&p.cache)), p.tokens.clone())
        };
        let draft_cache = self.draft.as_ref().map(|(cfg, _)| KvCache::f16(cfg));
        let slot = match self.free_slots.pop() {
            Some(slot) => {
                self.kvs[slot] = cache;
                if let (Some((_, kvs)), Some(d)) = (&mut self.draft, draft_cache) {
                    kvs[slot] = d;
                }
                slot
            }
            None => {
                self.kvs.push(cache);
                if let (Some((_, kvs)), Some(d)) = (&mut self.draft, draft_cache) {
                    kvs.push(d);
                }
                self.kvs.len() - 1
            }
        };
        let id = self.next_session;
        self.next_session += 1;
        let cached = context.len();
        // Ids only grow, so the list stays in id order: the fixed wave slots
        // deterministic sessions ride in.
        self.sessions.push(Session {
            id,
            spec,
            slot,
            context,
            cached,
            request: None,
            draft: Draft::default(),
            sources: Default::default(),
            asleep: false,
        });
        Ok(id)
    }

    pub fn close_session(&mut self, id: u64) -> Result<(), i32> {
        let at = self.sessions.iter().position(|s| s.id == id).ok_or(errno::ENOENT)?;
        let s = self.sessions.remove(at);
        // The caches of the slot are replaced on reuse; drop their rows now.
        self.kvs[s.slot] = KvCache::new(self.kvs[s.slot].format, self.cfg.n_layer);
        if let Some((cfg, kvs)) = &mut self.draft {
            kvs[s.slot] = KvCache::f16(cfg);
        }
        self.free_slots.push(s.slot);
        Ok(())
    }

    /// Whether a request may hold `total` positions in `slot`: within the
    /// model context (ERANGE), and its whole cache asked of the heap now,
    /// so a heap with no room refuses the request (ENOMEM), not a wave.
    pub(super) fn admit_cache(&mut self, slot: usize, total: usize) -> Result<(), i32> {
        if total > self.cfg.n_ctx {
            return Err(errno::ERANGE);
        }
        match self.reserve_cache(slot, total) {
            true => Ok(()),
            false => Err(errno::ENOMEM),
        }
    }

    /// Room in `slot` caches, the draft model included, for `positions`.
    fn reserve_cache(&mut self, slot: usize, positions: usize) -> bool {
        let draft = match &mut self.draft {
            Some((cfg, kvs)) => {
                kvs.get_mut(slot).is_none_or(|k| k.reserve(positions.min(cfg.n_ctx)))
            }
            None => true,
        };
        draft && self.kvs.get_mut(slot).is_some_and(|k| k.reserve(positions))
    }
}
