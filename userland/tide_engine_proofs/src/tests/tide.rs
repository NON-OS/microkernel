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
//! A wave through the streamed model gives every row the bits the resident
//! forward pass gives it, reads each unit once, and holds two at a time.

mod chain;
mod reach;

use super::forward::{bits, open};
use crate::memory::Memory;
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{ranges, Resident};
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Hooks, Plan, Prefetch, Tide, UnitKind};

#[test]
fn streamed_equals_resident() {
    let m = open("qwen3");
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
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };

    // Two sessions prefilled in one wave, then one decode wave for both.
    let rows: Vec<Row> = (0..3)
        .map(|pos| Row { slot: 0, pos })
        .chain((0..2).map(|pos| Row { slot: 1, pos }))
        .collect();
    let tokens = [5u32, 9, 13, 60, 2];
    let (mut a, mut b) = (
        [KvCache::f16(&m.cfg), KvCache::f16(&m.cfg)],
        [KvCache::f16(&m.cfg), KvCache::f16(&m.cfg)],
    );
    let streamed = wave(&t, &mut io, &rows, &tokens, &mut a, &[2, 4]).unwrap();
    let h = forward(cx, &rows, &tokens, &mut b).unwrap();
    let e = m.cfg.n_embd;
    let picked: Vec<f32> = [2, 4].iter().flat_map(|r| h[r * e..(r + 1) * e].to_vec()).collect();
    assert_eq!(bits(&streamed), bits(&logits(cx, &picked)), "prefill");

    let next = [Row { slot: 0, pos: 3 }, Row { slot: 1, pos: 2 }];
    let streamed = wave(&t, &mut io, &next, &[7, 8], &mut a, &[0, 1]).unwrap();
    let h = forward(cx, &next, &[7, 8], &mut b).unwrap();
    assert_eq!(bits(&streamed), bits(&logits(cx, &h)), "decode");
    assert_eq!(io.most_in_flight, 2, "the next unit is read while one computes, never more");
}

#[test]
fn the_plan_covers_the_model_once() {
    let m = open("qwen2");
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let layers: Vec<usize> = plan
        .units
        .iter()
        .filter_map(|u| match u.kind {
            UnitKind::Layer(l) => Some(l),
            UnitKind::Head { .. } => None,
        })
        .collect();
    assert_eq!(layers, (0..m.cfg.n_layer).collect::<Vec<_>>());
    let mut next_row = 0;
    for u in &plan.units {
        assert!(u.bytes() <= plan.max_unit);
        if let UnitKind::Head { first, rows } = u.kind {
            assert_eq!(first, next_row, "head chunks follow on");
            next_row += rows;
        }
    }
    assert_eq!(next_row, m.cfg.n_vocab, "every output row in some chunk");
    let largest_layer = m
        .refs
        .layers
        .iter()
        .map(|l| ranges(&l.core()).iter().map(|(s, e)| e - s).sum::<u64>())
        .max()
        .unwrap();
    assert_eq!(plan.max_unit, largest_layer, "no head chunk outgrows a layer");
    let before = io.bytes_read();
    let rows = [Row { slot: 0, pos: 0 }];
    wave(
        &Tide {
            pool: &Serial,
            kernels: &SCALAR,
            cfg: &m.cfg,
            refs: &m.refs,
            plan: &plan,
            hooks: Hooks::default(),
        },
        &mut io,
        &rows,
        &[1],
        &mut [KvCache::f16(&m.cfg)],
        &[0],
    )
    .unwrap();
    let units: u64 = plan.units.iter().map(|u| u.bytes()).sum();
    assert_eq!(
        io.bytes_read() - before,
        units + m.refs.embd.row_bytes() as u64,
        "each unit once, and one embedding row"
    );
}
