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
//! A mixture of experts: the router keeps the most probable experts with
//! weights summing to one, the output of a layer is its experts' added by hand,
//! a prompt in one batch equals the prompt in steps, and a streamed wave
//! gives the resident bits while reading only the experts its rows use.

use super::forward::{bits, open};
use crate::memory::Memory;
use crate::tiny::{EXPERTS, EXPERTS_USED};
use tide_engine::forward::{
    apply_experts, ffn_input, forward, logits, matmul, route, swiglu, Ctx, Row,
};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Ffn, Resident};
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Hooks, Plan, Prefetch, Tide};

#[test]
fn routes_are_the_most_probable_experts() {
    let m = open("qwen3moe");
    let x = m.cfg.experts.unwrap();
    assert_eq!((x.count as u64, x.used as u32, x.n_ff), (EXPERTS, EXPERTS_USED, 256));
    assert!(matches!(m.refs.layers[1].ffn, Ffn::Moe { .. }));
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let h = forward(
        cx,
        &(0..5).map(|pos| Row { slot: 0, pos }).collect::<Vec<_>>(),
        &[1, 2, 3, 4, 5],
        &mut [KvCache::f16(&m.cfg)],
    )
    .unwrap();
    let xf = ffn_input(cx, 1, &h);
    let routes = route(cx, 1, &xf);
    let Ffn::Moe { router, .. } = &m.refs.layers[1].ffn else { unreachable!() };
    let logits = matmul(cx, router, &xf);
    let e = m.cfg.n_embd;
    for (r, l) in logits.chunks_exact(x.count).enumerate() {
        let picks = &routes.picks[r * x.used..(r + 1) * x.used];
        let sum: f32 = picks.iter().map(|p| p.1).sum();
        assert!((sum - 1.0).abs() < 1e-5, "weights sum to one");
        let worst_kept = picks.iter().map(|p| l[p.0]).fold(f32::INFINITY, f32::min);
        assert!((0..x.count)
            .filter(|i| !picks.iter().any(|p| p.0 == *i))
            .all(|i| l[i] <= worst_kept));
        assert!(picks.windows(2).all(|w| l[w[0].0] >= l[w[1].0]), "most probable first");
        // The output of the layer is that of each kept expert, weighted, added in order.
        let row = &xf[r * e..(r + 1) * e];
        let mut want = vec![0f32; e];
        for (expert, w) in picks {
            let [g, u, d] = x.of(&m.refs.layers[1].ffn, *expert, e).unwrap();
            let y = swiglu(cx, &g, &u, &d, row);
            want.iter_mut().zip(&y).for_each(|(a, v)| *a += w * v);
        }
        let got = apply_experts(cx, 1, &xf, &routes);
        assert_eq!(bits(&got[r * e..(r + 1) * e]), bits(&want), "row {r}");
    }
}

#[test]
fn streamed_reads_only_the_experts_it_needs() {
    let m = open("qwen3moe");
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let t = Tide {
        pool: &Serial,
        kernels: &SCALAR,
        cfg: &m.cfg,
        refs: &m.refs,
        plan: &plan,
        hooks: Hooks::default(),
    };
    let rows = [Row { slot: 0, pos: 0 }];
    let (mut a, mut b) = ([KvCache::f16(&m.cfg)], [KvCache::f16(&m.cfg)]);
    let before = io.bytes_read();
    let streamed = wave(&t, &mut io, &rows, &[9], &mut a, &[0]).unwrap();
    let read = io.bytes_read() - before;
    let h = forward(cx, &rows, &[9], &mut b).unwrap();
    assert_eq!(bits(&streamed), bits(&logits(cx, &h)), "the resident bits");
    let units: u64 = plan.units.iter().map(|u| u.bytes()).sum();
    let Ffn::Moe { gate, up, down, .. } = &m.refs.layers[0].ffn else { unreachable!() };
    let all_experts = (gate.bytes + up.bytes + down.bytes) * m.cfg.n_layer as u64;
    let one_expert = all_experts / EXPERTS / m.cfg.n_layer as u64;
    let experts_read = read - units - m.refs.embd.row_bytes() as u64;
    assert!(
        experts_read <= one_expert * EXPERTS_USED as u64 * m.cfg.n_layer as u64 + 4096 * 6 * 2,
        "{experts_read} read of {all_experts}"
    );
    assert!(experts_read < all_experts, "one token reads only its experts");
}

#[test]
fn a_batch_equals_its_steps() {
    let m = open("qwen3moe");
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let tokens = [3u32, 17, 42, 5, 63, 0, 9];
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    let whole = forward(cx, &rows, &tokens, &mut [KvCache::f16(&m.cfg)]).unwrap();
    let mut kv = [KvCache::f16(&m.cfg)];
    let stepped: Vec<f32> = tokens
        .iter()
        .enumerate()
        .flat_map(|(pos, t)| forward(cx, &[Row { slot: 0, pos }], &[*t], &mut kv).unwrap())
        .collect();
    assert_eq!(bits(&whole), bits(&stepped));
}
