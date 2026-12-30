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
//! The tiny DeepSeek-V3 reads back with sigmoid scoring, groups and a
//! selection bias; routing matches a reference computed apart from the
//! engine; and a batch equals its steps and a streamed wave, which must
//! read the bias with the layer, gives the resident bits.

use super::forward::{bits, Open};
use crate::memory::Memory;
use crate::tiny_ds3::{model, BIAS};
use tide_engine::forward::{forward, logits, route, Ctx, Row};
use tide_engine::gguf::Gguf;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, Ffn, ModelRefs, Resident, Store};
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Hooks, Plan, Tide};

pub(crate) fn open() -> Open {
    open_file(model(11))
}

pub(crate) fn open_file(file: Vec<u8>) -> Open {
    let g = Gguf::parse(&file).unwrap();
    let cfg = Config::read(&g).unwrap();
    let refs = ModelRefs::read(&g, &cfg).unwrap();
    Open { file, cfg, refs }
}

#[test]
fn reads_back() {
    let m = open();
    let x = m.cfg.experts.unwrap();
    assert_eq!((x.sigmoid, x.groups, x.groups_used, x.norm, x.scale), (true, 2, 1, true, 2.0));
    assert!(matches!(m.refs.layers[1].ffn, Ffn::Moe { bias: Some(_), .. }));
}

/// The experts and weights of row r, computed in f64 from the router floats:
/// the better group by the sum of its biased sigmoids, its two experts
/// ordered by biased sigmoid, weighed by their plain sigmoids over their
/// sum, doubled.
fn reference(router: &[f32], x: &[f32]) -> Vec<(usize, f64)> {
    let p: Vec<f64> = router
        .chunks_exact(x.len())
        .map(|w| w.iter().zip(x).map(|(a, b)| f64::from(*a) * f64::from(*b)).sum::<f64>())
        .map(|l| 1.0 / (1.0 + (-l).exp()))
        .collect();
    let sel: Vec<f64> = p.iter().zip(BIAS).map(|(p, b)| p + f64::from(b)).collect();
    let g = if sel[2] + sel[3] > sel[0] + sel[1] { 2 } else { 0 };
    let (a, b) = if sel[g + 1] > sel[g] { (g + 1, g) } else { (g, g + 1) };
    let sum = p[a] + p[b];
    vec![(a, 2.0 * p[a] / sum), (b, 2.0 * p[b] / sum)]
}

#[test]
fn routing_matches_reference() {
    let m = open();
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let Ffn::Moe { router, .. } = &m.refs.layers[1].ffn else { unreachable!() };
    let router = store.f32s(router);
    let e = m.cfg.n_embd;
    let x: Vec<f32> =
        (0..8 * e).map(|i| ((i * 13) % 17) as f32 / 9.0 - 0.9 + (i / e) as f32 * 0.03).collect();
    let r = route(cx, 1, &x);
    let mut groups = [0; 2];
    for (row, picks) in r.picks.chunks_exact(2).enumerate() {
        let want = reference(&router, &x[row * e..(row + 1) * e]);
        for (got, want) in picks.iter().zip(&want) {
            assert_eq!(got.0, want.0, "row {row}");
            assert!((f64::from(got.1) - want.1).abs() < 1e-5, "row {row}: {got:?} {want:?}");
        }
        groups[picks[0].0 / 2] += 1;
    }
    assert!(groups.iter().all(|g| *g > 0), "every group chosen by some row: {groups:?}");
}

#[test]
fn batch_steps_and_tide_agree() {
    agree(&open());
}

/// A batch of the model equals its steps, and a streamed wave gives the
/// resident bits.
pub(crate) fn agree(m: &Open) {
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let tokens: Vec<u32> = (0..24u32).map(|i| (i * 5 + 1) % 64).collect();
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
