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
//! Agents as processes: a session not riding the waves can sleep, its cache
//! written to a vault (a kernel object on the drive in NONOS, a file on a
//! host) and its memory given back, then wake with every byte as it was, so
//! its tokens are the ones it would have made without sleeping.

use super::Engine;
use crate::kv::KvCache;
use crate::tide::IoError;
use alloc::sync::Arc;
use alloc::vec::Vec;
use tide_abi::errno;

/// Where sleeping sessions' caches are kept, by session id.
pub trait Vault {
    fn put(&mut self, key: u64, bytes: &[u8]) -> Result<(), IoError>;
    /// The bytes kept under `key`, left in the vault: an image is removed
    /// only once the session it holds is awake, so a session the heap has
    /// no room to wake sleeps on with its image kept.
    fn read(&mut self, key: u64) -> Result<Vec<u8>, IoError>;
    /// Removes the bytes kept under `key`.
    fn remove(&mut self, key: u64) -> Result<(), IoError>;
}

/// The answer to a wake that failed: ENOMEM when the heap had no room for
/// the image or its rows, EIO for the drive or an image that came back
/// changed.
fn refusal(e: IoError) -> i32 {
    match e {
        IoError::Memory => errno::ENOMEM,
        _ => errno::EIO,
    }
}

impl Engine {
    /// Puts a session to sleep. Its running request, if any, waits; the
    /// the cache of the draft is dropped and caught up again on waking.
    pub fn hibernate(&mut self, id: u64, vault: &mut dyn Vault) -> Result<(), i32> {
        let at = self.sessions.iter().position(|s| s.id == id).ok_or(errno::ENOENT)?;
        if self.sessions[at].asleep {
            return Ok(());
        }
        let slot = self.sessions[at].slot;
        let image = self.kvs[slot].image().ok_or(errno::ENOMEM)?;
        vault.put(id, &image).map_err(|_| errno::EIO)?;
        self.kvs[slot] = KvCache::new(self.kvs[slot].format, self.cfg.n_layer);
        if let Some((cfg, kvs)) = &mut self.draft {
            kvs[slot] = KvCache::f16(cfg);
        }
        let s = &mut self.sessions[at];
        s.asleep = true;
        s.draft.cached = 0;
        s.draft.proposed.clear();
        Ok(())
    }

    pub fn resume(&mut self, id: u64, vault: &mut dyn Vault) -> Result<(), i32> {
        let at = self.sessions.iter().position(|s| s.id == id).ok_or(errno::ENOENT)?;
        if !self.sessions[at].asleep {
            return Ok(());
        }
        let prefix = self.sessions[at].spec.prefix;
        let base = match prefix == [0; 32] {
            true => None,
            false => {
                let bits = self.kvs[self.sessions[at].slot].format.bits;
                let p =
                    self.prefixes.iter().find(|p| p.id == prefix && p.cache.format.bits == bits);
                Some(Arc::clone(&p.ok_or(errno::ENOENT)?.cache))
            }
        };
        let image = vault.read(id).map_err(refusal)?;
        let cache = KvCache::from_image(&image, base).map_err(refusal)?;
        if cache.len() != self.sessions[at].cached {
            return Err(errno::EIO);
        }
        vault.remove(id).map_err(|_| errno::EIO)?;
        let slot = self.sessions[at].slot;
        self.kvs[slot] = cache;
        self.sessions[at].asleep = false;
        Ok(())
    }

    /// Wakes every sleeping session that has a request running, so the
    /// next wave carries it.
    pub fn wake_busy(&mut self, vault: &mut dyn Vault) -> Result<usize, i32> {
        let busy: Vec<u64> = self
            .sessions
            .iter()
            .filter(|s| s.asleep && s.request.as_ref().is_some_and(|r| r.running()))
            .map(|s| s.id)
            .collect();
        busy.iter().try_for_each(|id| self.resume(*id, vault))?;
        Ok(busy.len())
    }

    /// Puts idle sessions to sleep, those that made a token longest ago
    /// first, until the caches in memory hold at most `budget` bytes.
    pub fn make_room(&mut self, budget: u64, vault: &mut dyn Vault) -> Result<usize, i32> {
        let mut idle: Vec<(u64, u64)> = self
            .sessions
            .iter()
            .filter(|s| !s.asleep && !s.busy())
            .map(|s| (s.request.as_ref().map_or(0, |r| r.last_wave), s.id))
            .collect();
        idle.sort_unstable();
        let mut slept = 0;
        for (_, id) in idle {
            if self.status(0).kv_bytes <= budget {
                break;
            }
            self.hibernate(id, vault)?;
            slept += 1;
        }
        Ok(slept)
    }
}
