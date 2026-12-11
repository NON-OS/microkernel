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
use super::moe::{apply_experts, route};
use super::Ctx;
use super::{matmul, rms_norm, rope, Row};
use crate::kv::KvCache;
use crate::model::{Config, Ffn, Store, TensorRef};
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
    attention_block(cx, layer, rows, h, kvs);
    let x = ffn_input(cx, layer, h);
    let out = match &cx.refs.layers[layer].ffn {
        Ffn::Dense { gate, up, down } => swiglu(cx, gate, up, down, &x),
        Ffn::Moe { .. } => {
            let routes = route(cx, layer, &x);
            apply_experts(cx, layer, &x, &routes)
        }
    };
    h.iter_mut().zip(&out).for_each(|(a, b)| *a += b);
}

/// The attention half of a layer, added into `h`.
pub fn attention_block(cx: Ctx, layer: usize, rows: &[Row], h: &mut [f32], kvs: &mut [KvCache]) {
    let (store, c) = (cx.store, cx.cfg);
    let l = &cx.refs.layers[layer];
    let x = normed(store, c, &l.attn_norm, h);
    let (mut q, mut k, mut v) = (matmul(cx, &l.q, &x), matmul(cx, &l.k, &x), matmul(cx, &l.v, &x));
    if let Some([qb, kb, vb]) = &l.qkv_bias {
        add_rows(&mut q, &store.f32s(qb));
        add_rows(&mut k, &store.f32s(kb));
        add_rows(&mut v, &store.f32s(vb));
    }
    if let Some([qn, kn]) = &l.qk_norm {
        norm_heads(&mut q, &store.f32s(qn), c.rms_eps);
        norm_heads(&mut k, &store.f32s(kn), c.rms_eps);
    }
    let (qd, kd, vd) = (c.q_dim(), c.kv_dim(), c.kv_dim_v());
    let factors = l.rope_freqs.map(|t| store.f32s(&t));
    for (i, row) in rows.iter().enumerate() {
        rope(
            &mut q[i * qd..(i + 1) * qd],
            c.head_dim,
            row.pos,
            c.rope_base,
            c.rope,
            factors.as_deref(),
        );
        rope(
            &mut k[i * kd..(i + 1) * kd],
            c.head_dim,
            row.pos,
            c.rope_base,
            c.rope,
            factors.as_deref(),
        );
        kvs[row.slot].write(layer, row.pos, &k[i * kd..(i + 1) * kd], &v[i * vd..(i + 1) * vd]);
    }
    let attended = attend(cx, layer, rows, &q, kvs);
    let o = matmul(cx, &l.o, &attended);
    h.iter_mut().zip(&o).for_each(|(a, b)| *a += b);
}

/// The input of the feed-forward half: every row normed.
pub fn ffn_input(cx: Ctx, layer: usize, h: &[f32]) -> Vec<f32> {
    normed(cx.store, cx.cfg, &cx.refs.layers[layer].ffn_norm, h)
}

/// One SwiGLU feed-forward over every row of `x`.
pub fn swiglu(cx: Ctx, gate: &TensorRef, up: &TensorRef, down: &TensorRef, x: &[f32]) -> Vec<f32> {
    let (g, u) = (matmul(cx, gate, x), matmul(cx, up, x));
    let act: Vec<f32> = g.iter().zip(&u).map(|(g, u)| (g / (1.0 + libm::expf(-g))) * u).collect();
    matmul(cx, down, &act)
}
