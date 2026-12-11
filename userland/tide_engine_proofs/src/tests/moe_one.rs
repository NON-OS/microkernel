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
//! The experts of a decoding step, all in two passes: the output of one row is each
//! the swiglu of chosen expert weighted and summed in the order the router chose
//! them, bit for bit, on one thread or four, scalar and on the best kernel class
//! this CPU runs.

use super::forward::open;
use tide_bench::Threads;
use tide_engine::forward::{apply_experts, route, swiglu, Ctx};
use tide_engine::kernels::{Kernels, SCALAR};
use tide_engine::model::{Ffn, Resident};
use tide_engine::pool::{Pool, Serial};

fn by_hand(cx: Ctx, layer: usize, x: &[f32]) -> (Vec<u32>, Vec<u32>) {
    let routes = route(cx, layer, x);
    let m = cx.cfg.experts.unwrap();
    let ffn = &cx.refs.layers[layer].ffn;
    let mut want = vec![0f32; x.len()];
    for (expert, w) in &routes.picks {
        let [g, u, d] = m.of(ffn, *expert, cx.cfg.n_embd).unwrap();
        let y = swiglu(cx, &g, &u, &d, x);
        want.iter_mut().zip(&y).for_each(|(a, y)| *a += w * y);
    }
    let got = apply_experts(cx, layer, x, &routes);
    let bits = |v: &[f32]| v.iter().map(|f| f.to_bits()).collect();
    (bits(&got), bits(&want))
}

#[test]
fn one_rows_experts_are_each_experts_swiglu_summed() {
    let m = open("qwen3moe");
    let store = Resident { file: &m.file };
    let layer = (0..m.cfg.n_layer).find(|l| matches!(m.refs.layers[*l].ffn, Ffn::Moe { .. }));
    let layer = layer.unwrap();
    let four = Threads::new(4).unwrap();
    let pools: [&dyn Pool; 2] = [&Serial, &four];
    let classes: [&Kernels; 2] = [&SCALAR, tide_bench::best()];
    for seed in 0..4u32 {
        let x: Vec<f32> = (0..m.cfg.n_embd)
            .map(|i| (((i as u32).wrapping_mul(2654435761) ^ seed) % 1000) as f32 / 500.0 - 1.0)
            .collect();
        for pool in pools {
            for kernels in classes {
                let cx = Ctx { pool, kernels, store: &store, cfg: &m.cfg, refs: &m.refs };
                let (got, want) = by_hand(cx, layer, &x);
                assert_eq!(got, want, "seed {seed}, class {:?}", kernels.class);
            }
        }
    }
}
