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
//! What a machine measures of itself to take its share of a model split
//! between the two machines of a pair (`split`): how long one layer of a
//! pass takes it, and how many layers its memory holds with their cache.
//! The pair splits by these (`tide_mesh::split`), so the faster machine
//! takes as many layers as it has room for.

use crate::forward::{embed, forward_span, Ctx, Row};
use crate::kv::KvCache;
use crate::model::{Config, Ffn, LayerRefs, ModelRefs};
use tide_abi::KvBits;

/// Nanoseconds one layer of a pass of one token takes on `cx`: the
/// fewest of `tries` passes through every layer, each on a cache of its
/// own, timed by `clock` in nanoseconds, over the count of the layers. A
/// pass of one token reads every weight of the layers once, as a decode
/// wave does. u64::MAX when the heap has no room for a pass.
pub fn layer_ns(cx: Ctx, tries: usize, clock: &mut dyn FnMut() -> u64) -> u64 {
    let (layers, rows) = (cx.cfg.n_layer, [Row { slot: 0, pos: 0 }]);
    let mut least = u64::MAX;
    for _ in 0..tries.max(1) {
        let mut kvs = [KvCache::f16(cx.cfg)];
        let mut h = embed(cx.store, cx.refs, &[0]);
        let start = clock();
        if forward_span(cx, &rows, &mut h, &mut kvs, 0..layers).is_err() {
            return u64::MAX;
        }
        least = least.min(clock().saturating_sub(start));
    }
    least / layers.max(1) as u64
}

/// The bytes a wave of `rows` rows, `logits` of them giving logits, works
/// in beside the caches, from the dimensions of the model: in a layer the
/// hidden states and their norm, Q, K and V, the attended values, their
/// projection and the product a matmul copies out (`4·n_embd` with the
/// head widths), then the wider of the feed-forward (gate, up, their
/// product and its copy, `4·n_ff`) and the experts a row is routed to
/// with their scores; at the head the norm and the copy a matmul prepares
/// of each row, and two copies of each logits row. The keys and values a row meets grow with its context and are
/// asked of the heap apart (`forward::attend`), so they are not in it.
pub fn wave_bytes(cfg: &Config, rows: usize, logits: usize) -> u64 {
    let (c, f32s) = (cfg, 4u64);
    let heads = c.n_head * (c.head_dim + c.head_dim_v);
    let attention = 4 * c.n_embd + c.q_dim() + c.kv_dim() + c.kv_dim_v() + heads;
    let latent = c.kv_rank + c.n_rot + c.q_rank;
    let experts = c.experts.map_or(0, |x| {
        x.count + x.used * (c.n_embd + 3 * x.n_ff) + c.n_embd + x.shared * 4 * x.n_ff
    });
    let row = (attention + latent + (4 * c.n_ff).max(experts)) as u64;
    let head = (2 * c.n_embd + 2 * c.n_vocab) as u64;
    f32s * (rows as u64 * row + logits as u64 * head)
}

/// The bytes of every tensor of a layer, its routed experts with them.
pub fn layer_bytes(layer: &LayerRefs) -> u64 {
    let routed = match &layer.ffn {
        Ffn::Moe { gate, up, down, .. } => gate.bytes + up.bytes + down.bytes,
        Ffn::Dense { .. } => 0,
    };
    layer.core().iter().map(|t| t.bytes).sum::<u64>() + routed
}

/// The bytes the cache of one layer takes for `tokens` tokens kept at
/// `bits`; None when the heads of the model are not whole blocks of them.
pub fn cache_bytes(cfg: &Config, bits: KvBits, tokens: usize) -> Option<u64> {
    let format = KvCache::for_model(cfg, bits)?.format;
    Some(((format.keys().row_bytes() + format.row_bytes()) * tokens) as u64)
}

/// How many layers of the model `free` bytes hold, each with a cache of
/// `cache` bytes: counted at the largest layer, so it holds whichever
/// layers of the model it is given, and never more than the model has.
pub fn room(refs: &ModelRefs, free: u64, cache: u64) -> usize {
    let largest = refs.layers.iter().map(layer_bytes).max().unwrap_or(0);
    let each = largest.saturating_add(cache).max(1);
    ((free / each) as usize).min(refs.layers.len())
}
