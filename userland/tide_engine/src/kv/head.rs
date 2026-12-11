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
//! The first positions of a cache as a cache of their own: a head that
//! reads them where they are, or a flat copy that reads nothing else.
//! And the bytes a set of caches holds, each shared cache counted once
//! however many read it.

use super::rows::Rows;
use super::KvCache;
use alloc::sync::Arc;
use alloc::vec::Vec;

impl KvCache {
    /// A cache that holds the first `len` positions of `whole` and reads
    /// them from it, copying none.
    pub fn head(whole: Arc<KvCache>, len: usize) -> KvCache {
        assert!(len <= whole.len(), "a head is never longer than its cache");
        let mut c = KvCache::on(whole);
        c.base_len = len;
        c
    }

    /// The first `len` positions copied, as stored, into a cache that
    /// shares nothing: a kept context that holds no chain of the caches it
    /// was read from.
    pub fn flat(&self, len: usize) -> KvCache {
        assert!(len <= self.len(), "a copy is never longer than its cache");
        let mut c = KvCache::new(self.format, self.k.len());
        for keys in [true, false] {
            let f = if keys { self.format.keys() } else { self.format };
            let rows = if keys { &mut c.k } else { &mut c.v };
            for (layer, r) in rows.iter_mut().enumerate() {
                let mut raw = Vec::with_capacity(len * f.row_bytes());
                (0..len).for_each(|pos| raw.extend_from_slice(self.row(keys, layer, pos)));
                *r = Rows::from_raw(&f, &raw);
            }
        }
        c
    }
}

/// The bytes `caches` hold, the caches they share included, each counted
/// once: a prefix read by many sessions, or kept only by a head of it, is
/// one cache.
pub fn held<'a>(caches: impl Iterator<Item = &'a KvCache>) -> u64 {
    let mut seen: Vec<*const KvCache> = Vec::new();
    let mut bytes = 0;
    for cache in caches {
        let mut at = Some(cache);
        while let Some(c) = at.filter(|c| !seen.contains(&(*c as *const KvCache))) {
            seen.push(c);
            bytes += c.bytes() as u64;
            at = c.base.as_deref();
        }
    }
    bytes
}
