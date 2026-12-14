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
//! Causal attention for every row and head at once: each row attends to its
//! own session positions up to its own, through the cache of the session.

use crate::kv::KvCache;
use crate::quant::{f16_to_f32, f32_to_f16};
use alloc::vec;
use alloc::vec::Vec;

use super::{Ctx, Row};

/// Rows a wave must have before its attention is done in blocks of rows
/// (attention_rows.rs); fewer, as a decoding step, are spread head by head.
const BLOCKED_FROM: usize = 16;

/// `q` holds the query heads of each row; the result, the attended values of each row.
/// Every row keys and values are already in the cache of its session.
pub fn attend(cx: Ctx, layer: usize, rows: &[Row], q: &[f32], kvs: &[KvCache]) -> Vec<f32> {
    if rows.len() >= BLOCKED_FROM {
        return super::attention_rows::attend_rows(cx, layer, rows, q, kvs);
    }
    let c = cx.cfg;
    let (kv_heads, hd, hv) = c.cache();
    let group = c.n_head / kv_heads;
    let mut out = vec![0f32; rows.len() * c.n_head * hv];
    // A task to each cache head of a row: its keys and values decoded once
    // for the `group` query heads that read them, not once for each.
    cx.pool.chunks(&mut out, group * hv, &|i, o| {
        let (row, cache_head) = (&rows[i / kv_heads], i % kv_heads);
        let kv = &kvs[row.slot];
        let n = row.pos + 1;
        let (mut ks, mut vs) = (vec![0f32; n * hd], vec![0f32; n * hv]);
        for t in 0..n {
            kv.key(cx.kernels, layer, t, cache_head, &mut ks[t * hd..(t + 1) * hd]);
            kv.value(cx.kernels, layer, t, cache_head, &mut vs[t * hv..(t + 1) * hv]);
        }
        for (g, o) in o.chunks_exact_mut(hv).enumerate() {
            let at = (i * group + g) * hd;
            one(cx, &q[at..at + hd], &ks, &vs, o);
        }
    });
    out
}

/// The one head of one row over its `ks` and `vs`, every position up to its own
/// decoded, into `o`.
pub(super) fn one(cx: Ctx, q: &[f32], ks: &[f32], vs: &[f32], o: &mut [f32]) {
    // The query meets f16 keys in f16, as ggml rounds it.
    let qh: Vec<f32> = q.iter().map(|v| f16_to_f32(f32_to_f16(*v))).collect();
    crate::kernels::attend::head(cx.kernels, &qh, ks, vs, cx.cfg.attn_scale, o);
}
