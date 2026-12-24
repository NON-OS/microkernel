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

//! The reach of a wave: a dense model read several units ahead gives the
//! bits of one read one ahead, reads every byte once and holds no more
//! than its reach allows; a model with a mixture of experts, dense layers
//! first, reads one ahead whatever the reach, its experts read in order
//! between its units.

use super::super::forward::{bits, open};
use crate::memory::Memory;
use tide_engine::forward::Row;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Hooks, Plan, Prefetch, Tide};

/// Two waves of `arch` read `reach` units ahead: their logits, the bytes
/// read, the most spans ever started and not taken, and the units.
fn run(arch: &'static str, reach: usize) -> (Vec<Vec<u32>>, u64, usize, usize) {
    let m = open(arch);
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let hooks = Hooks { reach, ..Hooks::default() };
    let (cfg, refs) = (&m.cfg, &m.refs);
    let t = Tide { pool: &Serial, kernels: &SCALAR, cfg, refs, plan: &plan, hooks };
    let mut kv = [KvCache::f16(&m.cfg)];
    let prompt = [Row { slot: 0, pos: 0 }, Row { slot: 0, pos: 1 }];
    let first = wave(&t, &mut io, &prompt, &[5, 9], &mut kv, &[1]).unwrap();
    let next = wave(&t, &mut io, &[Row { slot: 0, pos: 2 }], &[13], &mut kv, &[0]).unwrap();
    (vec![bits(&first), bits(&next)], io.bytes_read(), io.most_in_flight, plan.units.len())
}

#[test]
fn a_dense_model_reads_as_far_ahead_as_its_reach() {
    let (one, read, most, units) = run("qwen3", 1);
    assert_eq!(most, 2);
    assert!(units >= 3, "room for a reach of 2");
    for reach in [2, 3] {
        let (deep, deep_read, deep_most, _) = run("qwen3", reach);
        assert_eq!(deep, one, "reach {reach}: the same logits");
        assert_eq!(deep_read, read, "reach {reach}: every byte once");
        let want = (reach + 1).min(units);
        assert_eq!(deep_most, want, "the unit computed and up to {reach} after");
    }
}

#[test]
fn a_mixture_of_experts_reads_one_ahead() {
    let (one, read, most, _) = run("deepseek2", 1);
    let (deep, deep_read, deep_most, _) = run("deepseek2", 3);
    assert_eq!((deep, deep_read), (one, read));
    assert_eq!(deep_most, most);
}
