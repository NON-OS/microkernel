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
//! Rotary embedding pairs the dimensions of a head as each family does, divides
//! by Llama 3 factors, and the batch of a Llama model equals its steps and its
//! streamed wave its resident one.

use super::forward::{bits, open};
use crate::memory::Memory;
use tide_engine::forward::{forward, logits, Ctx, Row, Turn};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Resident, RopeStyle};
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Hooks, Plan, Tide};

/// Pair (j, k) of an 8-wide head turned by angle t: the definition.
fn turned(x: &[f32], j: usize, k: usize, t: f32) -> (f32, f32) {
    (x[j] * libm::cosf(t) - x[k] * libm::sinf(t), x[j] * libm::sinf(t) + x[k] * libm::cosf(t))
}

#[test]
fn pairs_and_factors() {
    let x: Vec<f32> = (0..8).map(|i| i as f32 * 0.25 - 1.0).collect();
    let (pos, base) = (5usize, 10_000f32);
    let step = libm::powf(base, -2.0 / 8.0);
    let angle = |i: usize| (0..i).fold(pos as f32, |t, _| t * step);
    let mut neox = x.clone();
    let turn = |style, factors| Turn { base, style, factors, yarn: None };
    turn(RopeStyle::Neox, None).apply(&mut neox, 8, 8, pos);
    let mut normal = x.clone();
    turn(RopeStyle::Normal, None).apply(&mut normal, 8, 8, pos);
    let factors = [1.0f32, 2.0, 4.0, 8.0];
    let mut scaled = x.clone();
    turn(RopeStyle::Normal, Some(&factors[..])).apply(&mut scaled, 8, 8, pos);
    for i in 0..4 {
        assert_eq!((neox[i], neox[i + 4]), turned(&x, i, i + 4, angle(i)), "NeoX pair {i}");
        assert_eq!(
            (normal[2 * i], normal[2 * i + 1]),
            turned(&x, 2 * i, 2 * i + 1, angle(i)),
            "normal pair {i}"
        );
        assert_eq!(
            (scaled[2 * i], scaled[2 * i + 1]),
            turned(&x, 2 * i, 2 * i + 1, angle(i) / factors[i]),
            "factor {i}"
        );
    }
}

#[test]
fn llama_batch_steps_and_tide_agree() {
    let m = open("llama");
    assert_eq!(m.cfg.rope, RopeStyle::Normal);
    assert!(m
        .refs
        .layers
        .iter()
        .all(|l| l.rope_freqs.is_some() && l.core().contains(&l.rope_freqs.unwrap())));
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let tokens = [2u32, 30, 7, 61];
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
    let streamed = wave(&t, &mut io, &rows, &tokens, &mut [KvCache::f16(&m.cfg)], &[3]).unwrap();
    assert_eq!(bits(&streamed), bits(&logits(cx, &whole[3 * m.cfg.n_embd..])));
}
