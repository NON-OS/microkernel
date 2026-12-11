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
//! Speculative waves make the tokens of a request in fewer waves and never
//! change them: with a draft that always agrees (the model itself) and
//! with one that rarely does (another model), every token is the one the
//! plain run makes.

use super::engine::{ask, spec, ID};
use super::forward::open;
use tide_abi::Receipt;
use tide_engine::engine::{Engine, Resident};
use tide_engine::forward::Ctx;
use tide_engine::gguf::Gguf;
use tide_engine::kernels::SCALAR;
use tide_engine::model::{Config, ModelRefs, Resident as Whole};
use tide_engine::pool::Serial;

/// Runs one session asking 12 tokens with `draft_k` proposals from the
/// tiny model of `draft_seed` (none when None), returning its receipt,
/// the waves it took and the proposals kept.
fn run(draft_seed: Option<u64>, draft_k: u32) -> (Receipt, u64, u64) {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut target = Resident::new(Ctx {
        pool: &Serial,
        kernels: &SCALAR,
        store: &store,
        cfg: &m.cfg,
        refs: &m.refs,
    });
    let dfile = crate::tiny::model("qwen3", draft_seed.unwrap_or(11));
    let g = Gguf::parse(&dfile).unwrap();
    let dcfg = Config::read(&g).unwrap();
    let drefs = ModelRefs::read(&g, &dcfg).unwrap();
    let dstore = Whole { file: &dfile };
    let mut draft = Resident::new(Ctx {
        pool: &Serial,
        kernels: &SCALAR,
        store: &dstore,
        cfg: &dcfg,
        refs: &drefs,
    });
    let mut e = Engine::new(m.cfg, ID);
    if draft_seed.is_some() {
        e.attach_draft(dcfg, [9; 32], true).unwrap();
    }
    let s = e.open_session(tide_engine::engine::SessionSpec { draft_k, ..spec(77) }).unwrap();
    let r = e.submit(s, ask(&[3, 1, 4, 1, 5], 12)).unwrap();
    let mut waves = 0;
    loop {
        let d = draft_seed.map(|_| &mut draft as &mut dyn tide_engine::engine::Runner);
        if e.step(&mut target, d, 8).unwrap() == 0 {
            break;
        }
        waves += 1;
    }
    let status = e.status(0);
    (e.receipt(r).unwrap(), waves, status.drafted_accepted)
}

#[test]
fn speculation_changes_waves_not_tokens() {
    let (plain, plain_waves, _) = run(None, 0);
    assert_eq!(plain_waves, 12);
    let (same, same_waves, kept) = run(Some(11), 4);
    assert_eq!(same.output_sha256, plain.output_sha256, "a draft that is the model");
    assert_eq!(same.draft_k, 4);
    assert!(same_waves <= 3 && kept >= 9, "{same_waves} waves, {kept} kept: every proposal agrees");
    let (other, other_waves, _) = run(Some(12345), 4);
    assert_eq!(other.output_sha256, plain.output_sha256, "a draft that is another model");
    assert!(other_waves <= plain_waves);
    let strip = |r: Receipt| Receipt { draft_k: 0, draft_sha256: [0; 32], ..r };
    assert_eq!(strip(same), plain, "the receipt differs in the draft it names, nothing else");
}

#[test]
fn a_draft_must_share_the_vocabulary() {
    let m = open("qwen3");
    let mut e = Engine::new(m.cfg, ID);
    let other = Config { n_vocab: m.cfg.n_vocab + 1, ..m.cfg };
    assert_eq!(e.attach_draft(other, [1; 32], true), Err(tide_abi::errno::EINVAL));
    assert_eq!(e.attach_draft(m.cfg, [1; 32], false), Err(tide_abi::errno::EINVAL));
    e.open_session(spec(1)).unwrap();
    assert_eq!(e.attach_draft(m.cfg, [1; 32], true), Err(tide_abi::errno::EBUSY));
}
