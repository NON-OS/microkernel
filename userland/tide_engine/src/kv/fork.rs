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
//! Forking the KV cache of a session: the positions of the parent frozen
//! behind an `Arc` and shared, read-only, by two new caches, the side that
//! goes on and the child. No position is copied; each side writes its own positions after
//! the fork point into rows of its own. Reads below the fork point walk
//! the shared caches (`KvCache::row`), one step a fork deep.

use super::KvCache;
use alloc::sync::Arc;

impl KvCache {
    /// The cache split in two at its current length: the first goes on
    /// where this one stood, the second is the child. Neither holds a
    /// position of its own yet, so `bytes` of each is 0 and the frozen
    /// positions are counted once, by the cache they live in.
    pub fn fork(self) -> (KvCache, KvCache) {
        let frozen = Arc::new(self);
        (KvCache::on(Arc::clone(&frozen)), KvCache::on(frozen))
    }
}
