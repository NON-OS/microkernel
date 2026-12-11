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
//! The tiny DeepSeek-V3 low-rank query: Q is `attn_q_b` applied to the
//! normed `attn_q_a` projection of the input, as an f64 reference computed
//! apart from the engine gives it, in every layer.

use super::deepseek3::open;
use tide_engine::forward::{query, Ctx};
use tide_engine::kernels::SCALAR;
use tide_engine::model::{Attn, Resident, Store};
use tide_engine::pool::Serial;

/// `x` times each row of `w`, every row `x.len()` wide.
fn rows(w: &[f32], x: &[f64]) -> Vec<f64> {
    w.chunks_exact(x.len()).map(|r| r.iter().zip(x).map(|(a, b)| f64::from(*a) * b).sum()).collect()
}

#[test]
fn query_matches_reference() {
    let m = open();
    assert_eq!(m.cfg.q_rank, 32);
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let e = m.cfg.n_embd;
    let x: Vec<f32> = (0..3 * e).map(|i| ((i * 7) % 23) as f32 / 11.0 - 1.0).collect();
    for layer in 0..m.cfg.n_layer {
        let Attn::Mla { q, q_a: Some([a, norm]), .. } = &m.refs.layers[layer].attn else {
            panic!("layer {layer} has no low-rank query");
        };
        let (q, a, norm) = (store.f32s(q), store.f32s(a), store.f32s(norm));
        let got = query(cx, layer, &x);
        for (row, xr) in x.chunks_exact(e).enumerate() {
            let xr: Vec<f64> = xr.iter().map(|v| f64::from(*v)).collect();
            let low = rows(&a, &xr);
            let mean = low.iter().map(|v| v * v).sum::<f64>() / low.len() as f64;
            let inv = 1.0 / (mean + f64::from(m.cfg.rms_eps)).sqrt();
            let low: Vec<f64> =
                low.iter().zip(&norm).map(|(v, w)| v * inv * f64::from(*w)).collect();
            let want = rows(&q, &low);
            let got = &got[row * want.len()..(row + 1) * want.len()];
            for (g, w) in got.iter().zip(&want) {
                assert!(
                    (f64::from(*g) - w).abs() < 1e-4 * (1.0 + w.abs()),
                    "layer {layer}: {g} {w}"
                );
            }
        }
    }
}
