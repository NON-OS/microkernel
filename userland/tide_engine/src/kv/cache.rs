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
//! The KV cache of a session in f16, as ggml keeps it by default: per layer, one
//! row of the keys of every KV head (and of its values) per position.

use crate::model::Config;
use crate::quant::{f16_to_f32, f32_to_f16};
use alloc::vec::Vec;

pub struct KvCache {
    kv_dim: usize,
    k: Vec<Vec<u16>>,
    v: Vec<Vec<u16>>,
}

impl KvCache {
    pub fn new(cfg: &Config) -> KvCache {
        KvCache {
            kv_dim: cfg.kv_dim(),
            k: (0..cfg.n_layer).map(|_| Vec::new()).collect(),
            v: (0..cfg.n_layer).map(|_| Vec::new()).collect(),
        }
    }

    /// Positions held: those every layer has, since a wave writes the
    /// layers in turn.
    pub fn len(&self) -> usize {
        self.k.iter().map(|l| l.len() / self.kv_dim).min().unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Stores position `pos` of `layer`, appending or overwriting. A gap
    /// would leave positions no one wrote, so it is the bug of a caller.
    pub fn write(&mut self, layer: usize, pos: usize, k: &[f32], v: &[f32]) {
        for (cache, x) in [(&mut self.k[layer], k), (&mut self.v[layer], v)] {
            let at = pos * self.kv_dim;
            assert!(at <= cache.len(), "KV position {pos} written past the cache's end");
            cache.truncate(at);
            cache.extend(x.iter().map(|x| f32_to_f16(*x)));
        }
    }

    /// Forgets every position from `len` on: drafted tokens the wave refused.
    pub fn truncate(&mut self, len: usize) {
        self.k.iter_mut().chain(self.v.iter_mut()).for_each(|l| l.truncate(len * self.kv_dim));
    }

    /// The keys of one KV head at one position, widened.
    pub fn key(&self, layer: usize, pos: usize, head: usize, head_dim: usize, out: &mut [f32]) {
        widen(&self.k[layer], pos * self.kv_dim + head * head_dim, out);
    }

    pub fn value(&self, layer: usize, pos: usize, head: usize, head_dim: usize, out: &mut [f32]) {
        widen(&self.v[layer], pos * self.kv_dim + head * head_dim, out);
    }

    /// Bytes the cache holds.
    pub fn bytes(&self) -> usize {
        self.k.iter().chain(self.v.iter()).map(|l| l.len() * 2).sum()
    }
}

fn widen(src: &[u16], at: usize, out: &mut [f32]) {
    let n = out.len();
    for (o, h) in out.iter_mut().zip(&src[at..at + n]) {
        *o = f16_to_f32(*h);
    }
}
