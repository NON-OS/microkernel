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
//! The KV cache of a session: per layer, a row of every KV head keys and one of
//! its values per position. A session opened on a shared prefix reads the
//! the positions of the prefix from the cache of the prefix, never copied, and keeps
//! only the positions after it.

use super::rows::Rows;
use super::KvFormat;
use crate::kernels::Kernels;
use crate::model::Config;
use alloc::sync::Arc;
use alloc::vec::Vec;
use tide_abi::KvBits;

pub struct KvCache {
    pub format: KvFormat,
    /// The shared prefix, positions 0..base_len, read and never written.
    pub(super) base: Option<Arc<KvCache>>,
    pub(super) base_len: usize,
    pub(super) k: Vec<Rows>,
    pub(super) v: Vec<Rows>,
}

impl KvCache {
    pub fn new(format: KvFormat, n_layer: usize) -> KvCache {
        let rows = |f: KvFormat| (0..n_layer).map(|_| Rows::new(&f)).collect();
        KvCache { format, base: None, base_len: 0, k: rows(format.keys()), v: rows(format) }
    }

    /// An f16 cache for a model, the format ggml keeps by default.
    pub fn f16(cfg: &Config) -> KvCache {
        let (heads, key, value) = cfg.cache();
        let format = KvFormat { bits: KvBits::F16, width: heads * value, key_width: heads * key };
        KvCache::new(format, cfg.n_layer)
    }

    /// A cache of `bits` for a model; None when its heads are not whole
    /// blocks of the quantized formats.
    pub fn for_model(cfg: &Config, bits: KvBits) -> Option<KvCache> {
        let (heads, key, value) = cfg.cache();
        let (keys, values) = ((heads * key, key), (heads * value, value));
        KvFormat::split(bits, keys, values).map(|f| KvCache::new(f, cfg.n_layer))
    }

    /// A cache that starts where `prefix` ends and shares its positions.
    pub fn on(prefix: Arc<KvCache>) -> KvCache {
        let mut c = KvCache::new(prefix.format, prefix.k.len());
        c.base_len = prefix.len();
        c.base = Some(prefix);
        c
    }

    /// Positions held: those every layer has, since a wave writes the
    /// layers in turn.
    pub fn len(&self) -> usize {
        self.base_len + self.k.iter().map(Rows::len).min().unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Stores position `pos` of `layer`, appending or overwriting. A gap, or
    /// a write into the shared prefix, is the bug of a caller.
    /// Room for `positions` positions, the shared prefix included, in
    /// the rows of every layer, asked of the allocator now: a request whose
    /// cache the heap cannot hold is refused before it starts, and its
    /// writes never grow a buffer. False when the heap has no room.
    pub fn reserve(&mut self, positions: usize) -> bool {
        let own = positions.saturating_sub(self.base_len);
        self.k.iter_mut().chain(self.v.iter_mut()).all(|r| r.reserve(own))
    }

    pub fn write(&mut self, layer: usize, pos: usize, k: &[f32], v: &[f32]) {
        assert!(pos >= self.base_len, "KV position {pos} is in the shared prefix");
        let (kf, vf) = (self.format.keys(), self.format);
        self.k[layer].put(&kf, pos - self.base_len, k);
        self.v[layer].put(&vf, pos - self.base_len, v);
    }

    /// Forgets every position from `len` on: drafted tokens the wave refused.
    /// The shared prefix is never cut.
    pub fn truncate(&mut self, len: usize) {
        assert!(len >= self.base_len, "a cache is never cut into its shared prefix");
        self.k.iter_mut().chain(self.v.iter_mut()).for_each(|l| l.truncate(len - self.base_len));
    }

    pub(super) fn row(&self, keys: bool, layer: usize, pos: usize) -> &[u8] {
        match &self.base {
            Some(b) if pos < self.base_len => b.row(keys, layer, pos),
            _ => (if keys { &self.k } else { &self.v })[layer].get(pos - self.base_len),
        }
    }

    /// The keys of one KV head at one position, widened.
    pub fn key(&self, k: &Kernels, layer: usize, pos: usize, head: usize, out: &mut [f32]) {
        self.format.keys().decode(k, self.row(true, layer, pos), head * out.len(), out);
    }

    pub fn value(&self, k: &Kernels, layer: usize, pos: usize, head: usize, out: &mut [f32]) {
        self.format.decode(k, self.row(false, layer, pos), head * out.len(), out);
    }

    /// Bytes this cache holds of its own; a shared prefix is counted once,
    /// by its owner.
    pub fn bytes(&self) -> usize {
        self.k.iter().chain(self.v.iter()).map(Rows::bytes).sum()
    }
}
