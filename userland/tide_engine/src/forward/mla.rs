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
//! The latent attention of DeepSeek-V2, computed as llama.cpp computes files
//! that keep the expansion whole of the latent: Q from the input; a latent of
//! `kv_rank` values, normed, and one shared rotary key part from it; each
//! head unturned K and its V expanded from the latent. The K of a head is its
//! unturned part then the shared turned part, so attention proceeds as
//! multi-head attention over 192-wide keys and 128-wide values.

use super::{matmul, rms_norm, Ctx, Row, Turn};
use crate::kv::KvCache;
use crate::model::{Attn, Expand};
use alloc::vec;
use alloc::vec::Vec;

/// The Q of every row before the rotary: from the input, or for a low-rank
/// query from the normed `q_a` projection of it.
pub fn query(cx: Ctx, layer: usize, x: &[f32]) -> Vec<f32> {
    let Attn::Mla { q, q_a, .. } = &cx.refs.layers[layer].attn else {
        return Vec::new();
    };
    let Some([a, norm]) = q_a else { return matmul(cx, q, x) };
    let qr = cx.cfg.q_rank;
    let a = matmul(cx, a, x);
    let w = cx.store.f32s(norm);
    let mut low = vec![0f32; a.len()];
    for (ar, lr) in a.chunks_exact(qr).zip(low.chunks_exact_mut(qr)) {
        rms_norm(ar, &w, cx.cfg.rms_eps, lr);
    }
    matmul(cx, q, &low)
}

/// The Q of every row, turned; every row K and V written to the caches.
pub fn project(cx: Ctx, layer: usize, rows: &[Row], x: &[f32], kvs: &mut [KvCache]) -> Vec<f32> {
    let c = cx.cfg;
    if c.absorbed {
        return super::mla_absorb::project(cx, layer, rows, x, kvs);
    }
    let Attn::Mla { kv_a, kv_norm, kv_b: Expand::Whole(kv_b), .. } = &cx.refs.layers[layer].attn
    else {
        return Vec::new();
    };
    let (hd, hv, rot, rank) = (c.head_dim, c.head_dim_v, c.n_rot, c.kv_rank);
    let nope = hd - rot;
    let mut q = query(cx, layer, x);
    let a = matmul(cx, kv_a, x);
    let w = cx.store.f32s(kv_norm);
    let mut latent = vec![0f32; rows.len() * rank];
    for (ar, lr) in a.chunks_exact(rank + rot).zip(latent.chunks_exact_mut(rank)) {
        rms_norm(&ar[..rank], &w, c.rms_eps, lr);
    }
    let kv = matmul(cx, kv_b, &latent);
    let turn = Turn::of(c, None);
    let (mut k, mut v) = (vec![0f32; c.n_head * hd], vec![0f32; c.n_head * hv]);
    for (i, row) in rows.iter().enumerate() {
        for head in q[i * c.q_dim()..(i + 1) * c.q_dim()].chunks_exact_mut(hd) {
            turn.apply(&mut head[nope..], rot, rot, row.pos);
        }
        let mut pe = a[i * (rank + rot) + rank..(i + 1) * (rank + rot)].to_vec();
        turn.apply(&mut pe, rot, rot, row.pos);
        let expanded = &kv[i * c.n_head * (nope + hv)..(i + 1) * c.n_head * (nope + hv)];
        for (h, e) in expanded.chunks_exact(nope + hv).enumerate() {
            k[h * hd..h * hd + nope].copy_from_slice(&e[..nope]);
            k[h * hd + nope..(h + 1) * hd].copy_from_slice(&pe);
            v[h * hv..(h + 1) * hv].copy_from_slice(&e[nope..]);
        }
        kvs[row.slot].write(layer, row.pos, &k, &v);
    }
    q
}
