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
//! Self-drafting (T21): the model with layers skipped proposes, the whole
//! model checks, and the tokens are the plain run whatever is skipped.

use super::engine::{ask, spec, ID};
use super::forward::open;
use tide_abi::Receipt;
use tide_engine::engine::{Engine, Resident, Runner, SessionSpec};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{self_draft_sha256, skipping, Resident as Whole, SkipError};
use tide_engine::pool::Serial;

/// One session asking 12 tokens, drafted by the model keeping `keep`
/// (no draft when None): its receipt, waves and proposals kept.
fn run(keep: Option<&[usize]>) -> (Receipt, u64, u64) {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut target = Resident::new(cx);
    let (dcfg, drefs) = skipping(&m.cfg, &m.refs, keep.unwrap_or(&[0])).unwrap();
    let mut draft = Resident::new(Ctx { cfg: &dcfg, refs: &drefs, ..cx });
    let mut e = Engine::new(m.cfg, ID);
    if let Some(keep) = keep {
        e.attach_draft(dcfg, self_draft_sha256(&ID.sha256, keep), true).unwrap();
    }
    let k = if keep.is_some() { 4 } else { 0 };
    let s = e.open_session(SessionSpec { draft_k: k, ..spec(77) }).unwrap();
    let r = e.submit(s, ask(&[3, 1, 4, 1, 5], 12)).unwrap();
    let mut waves = 0;
    loop {
        let d = keep.map(|_| &mut draft as &mut dyn Runner);
        if e.step(&mut target, d, 8).unwrap() == 0 {
            break;
        }
        waves += 1;
    }
    (e.receipt(r).unwrap(), waves, e.status(0).drafted_accepted)
}

#[test]
fn keeping_every_layer_is_the_model() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let all: Vec<usize> = (0..m.cfg.n_layer).collect();
    let (cfg, refs) = skipping(&m.cfg, &m.refs, &all).unwrap();
    let skip = Ctx { cfg: &cfg, refs: &refs, ..cx };
    let rows: Vec<Row> = (0..3).map(|pos| Row { slot: 0, pos }).collect();
    let run = |cx: Ctx| {
        let mut kv = [KvCache::f16(cx.cfg)];
        let h = forward(cx, &rows, &[3, 1, 4], &mut kv).unwrap();
        logits(cx, &h).iter().map(|v| v.to_bits()).collect::<Vec<u32>>()
    };
    assert_eq!(run(skip), run(cx));
}

#[test]
fn a_self_draft_changes_waves_not_tokens() {
    let (plain, plain_waves, _) = run(None);
    let layers = open("qwen3").cfg.n_layer;
    assert!(layers > 1, "the tiny model has layers to skip");
    let all: Vec<usize> = (0..layers).collect();
    let (whole, whole_waves, kept) = run(Some(&all));
    assert_eq!(whole.output_sha256, plain.output_sha256);
    assert!(whole_waves < plain_waves && kept > 0, "a draft that is the model is kept");
    let (first, _, _) = run(Some(&[0]));
    assert_eq!(first.output_sha256, plain.output_sha256, "one layer of {layers} drafting");
    assert_eq!(first.draft_sha256, self_draft_sha256(&ID.sha256, &[0]));
}

#[test]
fn a_skip_keeps_ascending_layers_of_the_model() {
    let m = open("qwen3");
    let n = m.cfg.n_layer;
    assert_eq!(skipping(&m.cfg, &m.refs, &[]).err(), Some(SkipError::Empty));
    assert_eq!(skipping(&m.cfg, &m.refs, &[0, 0]).err(), Some(SkipError::Order));
    assert_eq!(skipping(&m.cfg, &m.refs, &[n]).err(), Some(SkipError::Range));
    assert_ne!(self_draft_sha256(&ID.sha256, &[0]), self_draft_sha256(&ID.sha256, &[1]));
}
