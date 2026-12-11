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
//! A fitted mixture keeps the experts a profile chose most in memory and
//! reads the rest through the tide: it gives the bits of the full model, reads
//! less from the drive, and its digest names exactly what it keeps.

use super::forward::{bits, open, Open};
use crate::memory::Memory;
use crate::tiny::EXPERTS_USED;
use core::cell::RefCell;
use tide_engine::forward::Row;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Ffn;
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, ExpertCache, Fitted, Hooks, Plan, Prefetch, Profile, Tide};

/// Runs `tokens` as one prompt through the tide and returns the last row
/// logits and the bytes read.
fn run(m: &Open, hooks: Hooks, tokens: &[u32]) -> (Vec<u32>, u64) {
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let t =
        Tide { pool: &Serial, kernels: &SCALAR, cfg: &m.cfg, refs: &m.refs, plan: &plan, hooks };
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    let before = io.bytes_read();
    let l =
        wave(&t, &mut io, &rows, tokens, &mut [KvCache::f16(&m.cfg)], &[tokens.len() - 1]).unwrap();
    (bits(&l), io.bytes_read() - before)
}

#[test]
fn a_fitted_model_is_the_full_model_read_less() {
    let m = open("qwen3moe");
    let x = m.cfg.experts.unwrap();
    let profile = RefCell::new(Profile::new(m.cfg.n_layer, x.count));
    let workload = [7u32, 8, 9, 10, 11, 12];
    run(&m, Hooks { profile: Some(&profile), ..Hooks::default() }, &workload);
    let p = profile.into_inner();
    let chosen: u64 = p.counts.iter().flatten().sum();
    assert_eq!(
        chosen,
        (workload.len() * EXPERTS_USED as usize * m.cfg.n_layer) as u64,
        "every choice counted"
    );

    let Ffn::Moe { gate, up, down, .. } = &m.refs.layers[0].ffn else { unreachable!() };
    let expert = (gate.bytes + up.bytes + down.bytes) / x.count as u64;
    let fitted = p.fit(3 * expert, expert);
    assert_eq!(fitted.experts(), 3, "as many as the budget holds");
    let top = p.counts.iter().flatten().copied().max().unwrap();
    assert!(
        fitted.keep.iter().enumerate().any(|(l, k)| k.iter().any(|e| p.counts[l][*e] == top)),
        "the most chosen is kept"
    );

    let mut io = Memory::new(&m.file);
    let cache = ExpertCache::load(&fitted, &m.cfg, &m.refs, &mut io).unwrap();
    assert_eq!(cache.bytes(), 3 * expert);
    assert_eq!(ExpertCache::size(&fitted, &m.cfg, &m.refs), cache.bytes(), "known before");
    let other = [40u32, 41, 7, 8, 63];
    let (full, full_read) = run(&m, Hooks::default(), &other);
    let (fit, fit_read) = run(&m, Hooks { experts: Some(&cache), ..Hooks::default() }, &other);
    assert_eq!(fit, full, "the full model's bits");
    assert!(fit_read < full_read, "{fit_read} read against {full_read}");

    let sha = [5; 32];
    let none = Fitted { keep: vec![Vec::new(); m.cfg.n_layer] };
    assert_ne!(fitted.digest(&sha, x.count), none.digest(&sha, x.count));
    let file = fitted.file(&sha, x.count).unwrap();
    assert_eq!(Fitted::from_file(&file, m.cfg.n_layer, x.count, &sha), Ok(fitted));
}
