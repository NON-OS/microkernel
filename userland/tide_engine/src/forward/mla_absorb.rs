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
//! Latent attention absorbed, as llama.cpp computes files with a split
//! expansion. A head scores the cache through its unturned query taken
//! into the latent by `attn_k_b` (a dot with each row of the head) beside
//! its turned part. The cache holds, per position, one key of the normed
//! latent and its turned part, and the normed latent as the value. The
//! attended latent of each head then leaves through its rows of
//! `attn_v_b`. The scores equal those of the expanded heads, so the scale
//! is the same.

use super::{matmul, query, rms_norm, Ctx, Row, Turn};
use crate::kv::KvCache;
use crate::model::{Attn, Expand, TensorRef};
use alloc::vec;
use alloc::vec::Vec;

/// `w` times the first `w.row_len` of the `width` values of head `h` in
/// each row of `xs` (laid out row then head): `w.rows` values per row.
fn per_head(cx: Ctx, w: &TensorRef, xs: &[f32], heads: usize, width: usize, h: usize) -> Vec<f32> {
    let gathered: Vec<f32> = xs
        .chunks_exact(heads * width)
        .flat_map(|r| r[h * width..h * width + w.row_len].iter().copied())
        .collect();
    matmul(cx, w, &gathered)
}

fn split(cx: Ctx, layer: usize) -> Option<(TensorRef, TensorRef)> {
    match &cx.refs.layers[layer].attn {
        Attn::Mla { kv_b: Expand::Split { k, v }, .. } => Some((*k, *v)),
        _ => None,
    }
}

/// The absorbed query of every row, `kv_rank + n_rot` per head; the
/// latent key and value of every row written to the caches.
pub fn project(cx: Ctx, layer: usize, rows: &[Row], x: &[f32], kvs: &mut [KvCache]) -> Vec<f32> {
    let c = cx.cfg;
    let (Attn::Mla { kv_a, kv_norm, .. }, Some((k_b, _))) =
        (&cx.refs.layers[layer].attn, split(cx, layer))
    else {
        return Vec::new();
    };
    let (hd, rot, rank, heads) = (c.head_dim, c.n_rot, c.kv_rank, c.n_head);
    let (nope, width) = (hd - rot, rank + rot);
    let mut q = query(cx, layer, x);
    let mut out = vec![0f32; rows.len() * heads * width];
    let turn = Turn::of(c, None);
    for (i, row) in rows.iter().enumerate() {
        for head in q[i * heads * hd..(i + 1) * heads * hd].chunks_exact_mut(hd) {
            turn.apply(&mut head[nope..], rot, rot, row.pos);
        }
    }
    for h in 0..heads {
        let taken = per_head(cx, &k_b.row_range(h * rank, rank), &q, heads, hd, h);
        for (i, t) in taken.chunks_exact(rank).enumerate() {
            let at = (i * heads + h) * width;
            out[at..at + rank].copy_from_slice(t);
            out[at + rank..at + width]
                .copy_from_slice(&q[(i * heads + h) * hd + nope..(i * heads + h + 1) * hd]);
        }
    }
    let a = matmul(cx, kv_a, x);
    let w = cx.store.f32s(kv_norm);
    let mut key = vec![0f32; width];
    for (row, ar) in rows.iter().zip(a.chunks_exact(width)) {
        rms_norm(&ar[..rank], &w, c.rms_eps, &mut key[..rank]);
        key[rank..].copy_from_slice(&ar[rank..]);
        turn.apply(&mut key[rank..], rot, rot, row.pos);
        kvs[row.slot].write(layer, row.pos, &key, &key[..rank]);
    }
    out
}

/// The attended latent of every row and head (`kv_rank` each) through the
/// rows of the head in `attn_v_b`: the values of the expanded heads.
pub fn values(cx: Ctx, layer: usize, attended: &[f32]) -> Vec<f32> {
    let Some((_, v_b)) = split(cx, layer) else { return attended.to_vec() };
    let (heads, rank, hv) = (cx.cfg.n_head, cx.cfg.kv_rank, cx.cfg.head_dim_v);
    let mut out = vec![0f32; attended.len() / rank * hv];
    for h in 0..heads {
        let y = per_head(cx, &v_b.row_range(h * hv, hv), attended, heads, rank, h);
        for (i, yh) in y.chunks_exact(hv).enumerate() {
            out[(i * heads + h) * hv..(i * heads + h + 1) * hv].copy_from_slice(yh);
        }
    }
    out
}
