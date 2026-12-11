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
//! The feed-forward of a mixture of experts, as llama.cpp computes it: the
//! experts of each row chosen from the router logits (`choose`), and added
//! in the order chosen.
//! Every row is computed alone, so its result does not depend on the rows
//! beside it or on which other experts the wave reads.

use super::{matmul, swiglu, Ctx};
use alloc::vec;
use alloc::vec::Vec;

/// For each row, its experts in the order chosen and their weights.
pub struct Routes {
    pub used: usize,
    pub picks: Vec<(usize, f32)>,
}

impl Routes {
    /// Every expert some row uses, in ascending order.
    pub fn needed(&self) -> Vec<usize> {
        let mut all: Vec<usize> = self.picks.iter().map(|p| p.0).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
}

pub fn route(cx: Ctx, layer: usize, x: &[f32]) -> Routes {
    let (crate::model::Ffn::Moe { router, bias, .. }, Some(m)) =
        (&cx.refs.layers[layer].ffn, cx.cfg.experts)
    else {
        return Routes { used: 0, picks: Vec::new() };
    };
    let logits = matmul(cx, router, x);
    let bias = bias.map(|b| cx.store.f32s(&b));
    let mut picks = Vec::new();
    for l in logits.chunks_exact(m.count) {
        picks.extend(super::choose::choose(&m, l, bias.as_deref()));
    }
    Routes { used: m.used, picks }
}

/// The experts' output for every row; `cx.store` holds every needed one.
pub fn apply_experts(cx: Ctx, layer: usize, x: &[f32], routes: &Routes) -> Vec<f32> {
    let (ffn, e) = (&cx.refs.layers[layer].ffn, cx.cfg.n_embd);
    let Some(m) = cx.cfg.experts else { return vec![0.0; x.len()] };
    let rows = x.len() / e;
    if rows == 1 {
        let picks = &routes.picks[..routes.used];
        let mats: Option<Vec<_>> = picks.iter().map(|p| m.of(ffn, p.0, e)).collect();
        if let Some(out) = mats.and_then(|mats| super::moe_one::one_row(cx, x, picks, &mats)) {
            return out;
        }
    }
    // Each (row, pick) expert output, filled expert by expert.
    let mut outs = vec![0f32; rows * routes.used * e];
    for expert in routes.needed() {
        let Some([gate, up, down]) = m.of(ffn, expert, e) else { continue };
        let users: Vec<usize> =
            (0..rows * routes.used).filter(|k| routes.picks[*k].0 == expert).collect();
        let xs: Vec<f32> = users
            .iter()
            .flat_map(|k| x[k / routes.used * e..(k / routes.used + 1) * e].iter().copied())
            .collect();
        let y = swiglu(cx, &gate, &up, &down, &xs);
        for (k, yk) in users.iter().zip(y.chunks_exact(e)) {
            outs[k * e..(k + 1) * e].copy_from_slice(yk);
        }
    }
    let mut out = vec![0f32; rows * e];
    for (r, o) in out.chunks_exact_mut(e).enumerate() {
        for j in 0..routes.used {
            let (k, w) = (r * routes.used + j, routes.picks[r * routes.used + j].1);
            o.iter_mut().zip(&outs[k * e..(k + 1) * e]).for_each(|(a, y)| *a += w * y);
        }
    }
    out
}

/// Adds the shared experts of the layer to `out`, the routed experts' sum, as
/// DeepSeek-V2 does; they are part of the core of the layer, read with it.
pub fn add_shared(cx: Ctx, layer: usize, x: &[f32], out: &mut [f32]) {
    if let crate::model::Ffn::Moe { shared: Some([gate, up, down]), .. } =
        &cx.refs.layers[layer].ffn
    {
        let s = swiglu(cx, gate, up, down, x);
        out.iter_mut().zip(&s).for_each(|(a, b)| *a += b);
    }
}
