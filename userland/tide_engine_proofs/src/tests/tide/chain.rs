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

//! Chained waves: each reads the first unit of the next during its head,
//! gives the bits of waves that each start their own, reads no byte more,
//! and leaves nothing started after the last.

use super::super::forward::{bits, open};
use crate::memory::Memory;
use core::cell::Cell;
use tide_engine::engine::{Riding, Runner};
use tide_engine::forward::Row;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Chain, Hooks, Plan, Prefetch, Tide};

/// Three waves of one session, chained or not: their logits, the spans
/// waiting after each, and the bytes read.
fn run(chained: bool) -> (Vec<Vec<u32>>, Vec<usize>, u64) {
    let m = open("qwen3");
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let chain = Cell::new(Chain::default());
    let hooks = Hooks { chain: chained.then_some(&chain), ..Hooks::default() };
    let t =
        Tide { pool: &Serial, kernels: &SCALAR, cfg: &m.cfg, refs: &m.refs, plan: &plan, hooks };
    let mut kv = [KvCache::f16(&m.cfg)];
    let waves: [(&[Row], &[u32]); 3] = [
        (&[Row { slot: 0, pos: 0 }, Row { slot: 0, pos: 1 }], &[5, 9]),
        (&[Row { slot: 0, pos: 2 }], &[13]),
        (&[Row { slot: 0, pos: 3 }], &[60]),
    ];
    let (mut out, mut waiting) = (Vec::new(), Vec::new());
    for (k, (rows, tokens)) in waves.iter().enumerate() {
        chain.set(Chain { more: k + 1 < waves.len(), ..chain.get() });
        let l = wave(&t, &mut io, rows, tokens, &mut kv, &[rows.len() - 1]).unwrap();
        out.push(bits(&l));
        waiting.push(io.waiting());
    }
    assert!(io.most_in_flight <= 2, "never more than the unit computed and the next");
    (out, waiting, io.bytes_read())
}

#[test]
fn chained_waves_read_ahead_and_give_the_same_bits() {
    let (alone, waiting_alone, read_alone) = run(false);
    let (chained, waiting, read) = run(true);
    assert_eq!(chained, alone, "the same logits");
    assert_eq!(read, read_alone, "no byte read twice or left unread");
    assert_eq!(waiting_alone, [0, 0, 0]);
    assert_eq!(waiting, [1, 1, 0], "the next wave's first unit started, none after the last");
}

#[test]
fn the_engine_runner_chains_its_waves() {
    let m = open("qwen3");
    let steps = [
        (Row { slot: 0, pos: 0 }, 5u32),
        (Row { slot: 0, pos: 1 }, 9),
        (Row { slot: 0, pos: 2 }, 13),
    ];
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
    let mut kv = [KvCache::f16(&m.cfg)];
    let want: Vec<_> = steps
        .iter()
        .map(|(r, k)| bits(&wave(&t, &mut io, &[*r], &[*k], &mut kv, &[0]).unwrap()))
        .collect();

    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let mut r = Riding::new((Serial, &SCALAR), (m.cfg, m.refs.clone(), plan), io, None);
    let mut kv = [KvCache::f16(&m.cfg)];
    for ((row, token), want) in steps.iter().zip(want) {
        assert_eq!(bits(&r.run(&[*row], &[*token], &mut kv, &[0]).unwrap()), want);
        assert_eq!(r.io.waiting(), 1, "the first unit of the next wave started");
    }
}
