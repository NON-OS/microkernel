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
//! One transformer layer applied to a batch of rows: attention, then the
//! SwiGLU feed-forward, each added back into the rows' hidden states.

use super::attention::attend;
use super::Ctx;
use super::{matmul, rms_norm, rope_neox, Row};
use crate::kv::KvCache;
use crate::model::{Config, Store, TensorRef};
use alloc::vec;
use alloc::vec::Vec;

/// The hidden state of every row, normed by `weight`.
fn normed(store: &dyn Store, c: &Config, t: &TensorRef, h: &[f32]) -> Vec<f32> {
    let w = store.f32s(t);
    let mut out = vec![0f32; h.len()];
    for (x, o) in h.chunks_exact(c.n_embd).zip(out.chunks_exact_mut(c.n_embd)) {
        rms_norm(x, &w, c.rms_eps, o);
    }
    out
}

/// Adds `bias` to each `bias.len()`-wide row of `x`.
fn add_rows(x: &mut [f32], bias: &[f32]) {
    x.chunks_exact_mut(bias.len()).for_each(|r| r.iter_mut().zip(bias).for_each(|(v, b)| *v += b));
}

/// Norms each head of each row by the per-head weight `w`, Qwen3 QK norm.
fn norm_heads(x: &mut [f32], w: &[f32], eps: f32) {
    let mut tmp = vec![0f32; w.len()];
    for head in x.chunks_exact_mut(w.len()) {
        rms_norm(head, w, eps, &mut tmp);
        head.copy_from_slice(&tmp);
    }
}

/// Applies layer `layer` to the hidden state of every row in `h`, writing each
/// row keys and values into the cache of its session.
pub fn apply_layer(cx: Ctx, layer: usize, rows: &[Row], h: &mut [f32], kvs: &mut [KvCache]) {
    let (pool, store, c) = (cx.pool, cx.store, cx.cfg);
    let l = &cx.refs.layers[layer];
    let x = normed(store, c, &l.attn_norm, h);
    let (mut q, mut k, mut v) = (
        matmul(pool, store, &l.q, &x),
        matmul(pool, store, &l.k, &x),
        matmul(pool, store, &l.v, &x),
    );
    if let Some([qb, kb, vb]) = &l.qkv_bias {
        add_rows(&mut q, &store.f32s(qb));
        add_rows(&mut k, &store.f32s(kb));
        add_rows(&mut v, &store.f32s(vb));
    }
    if let Some([qn, kn]) = &l.qk_norm {
        norm_heads(&mut q, &store.f32s(qn), c.rms_eps);
        norm_heads(&mut k, &store.f32s(kn), c.rms_eps);
    }
    let (qd, kd) = (c.q_dim(), c.kv_dim());
    for (i, row) in rows.iter().enumerate() {
        rope_neox(&mut q[i * qd..(i + 1) * qd], c.head_dim, row.pos, c.rope_base);
        rope_neox(&mut k[i * kd..(i + 1) * kd], c.head_dim, row.pos, c.rope_base);
        kvs[row.slot].write(layer, row.pos, &k[i * kd..(i + 1) * kd], &v[i * kd..(i + 1) * kd]);
    }
    let attended = attend(pool, c, layer, rows, &q, kvs);
    let o = matmul(pool, store, &l.o, &attended);
    h.iter_mut().zip(&o).for_each(|(a, b)| *a += b);

    let x = normed(store, c, &l.ffn_norm, h);
    let gate = matmul(pool, store, &l.gate, &x);
    let up = matmul(pool, store, &l.up, &x);
    let act: Vec<f32> =
        gate.iter().zip(&up).map(|(g, u)| (g / (1.0 + libm::expf(-g))) * u).collect();
    let down = matmul(pool, store, &l.down, &act);
    h.iter_mut().zip(&down).for_each(|(a, b)| *a += b);
}
