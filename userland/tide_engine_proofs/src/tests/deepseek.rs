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
//! The tiny DeepSeek-V2 reads back with its latent attention, YaRN and
//! experts; a batch equals its steps; a streamed wave, which reads the
//! routed experts apart from the shared one, gives the resident bits; and
//! routing keeps the weights of the softmax, scaled, without renormalizing.

use super::forward::{bits, open};
use crate::memory::Memory;
use tide_engine::forward::{forward, logits, route, Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Arch, Attn, Ffn, Resident, RopeStyle};
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Hooks, Plan, Tide};

#[test]
fn reads_back() {
    let m = open("deepseek2");
    let c = m.cfg;
    assert_eq!(
        (c.arch, c.rope, c.head_dim, c.head_dim_v, c.n_rot),
        (Arch::DeepSeek2, RopeStyle::Normal, 64, 32, 16)
    );
    assert_eq!((c.n_head_kv, c.kv_rank, c.dense_lead), (4, 64, 1));
    let x = c.experts.unwrap();
    assert_eq!((x.shared, x.norm, x.scale), (1, false, 2.0));
    let y = c.yarn.unwrap();
    assert_eq!(y.freq_scale, 0.25);
    // The rule of DeepSeek-V2: the scales cancel in the rotary and the
    // attention takes the log multiplier (0.0707 / 0.1) squared.
    let ln4 = libm::logf(4.0);
    let rope = (1.0 / (1.0 + 0.1 * ln4)) * (1.0 + 0.1 * ln4);
    let m_k = rope * (1.0 + 0.1 * (0.0707f32 / 0.1) * ln4);
    assert_eq!((y.mscale, c.attn_scale), (rope, m_k * m_k / 8.0));
    assert!(m.refs.layers.iter().all(|l| matches!(l.attn, Attn::Mla { .. })));
    assert!(matches!(m.refs.layers[0].ffn, Ffn::Dense { .. }));
    assert!(matches!(m.refs.layers[1].ffn, Ffn::Moe { shared: Some(_), .. }));
}

#[test]
fn batch_steps_and_tide_agree() {
    let m = open("deepseek2");
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    // Positions past the 32 the YaRN stretch starts from.
    let tokens: Vec<u32> = (0..40u32).map(|i| (i * 7 + 3) % 64).collect();
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    let whole = forward(cx, &rows, &tokens, &mut [KvCache::f16(&m.cfg)]).unwrap();
    let mut kv = [KvCache::f16(&m.cfg)];
    let steps: Vec<f32> = tokens
        .iter()
        .enumerate()
        .flat_map(|(pos, t)| forward(cx, &[Row { slot: 0, pos }], &[*t], &mut kv).unwrap())
        .collect();
    assert_eq!(bits(&whole), bits(&steps));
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
    let last = tokens.len() - 1;
    let streamed = wave(&t, &mut io, &rows, &tokens, &mut [KvCache::f16(&m.cfg)], &[last]).unwrap();
    assert_eq!(bits(&streamed), bits(&logits(cx, &whole[last * m.cfg.n_embd..])));
}

#[test]
fn weights_are_scaled_not_renormalized() {
    let m = open("deepseek2");
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let x: Vec<f32> = (0..3 * m.cfg.n_embd).map(|i| ((i * 13) % 17) as f32 / 9.0 - 0.9).collect();
    let r = route(cx, 1, &x);
    for row in r.picks.chunks_exact(2) {
        let sum: f32 = row.iter().map(|p| p.1).sum();
        // Two of four softmax weights, doubled: more than half of 2, less than 2.
        assert!(sum > 1.0 && sum < 2.0, "{sum}");
    }
}
