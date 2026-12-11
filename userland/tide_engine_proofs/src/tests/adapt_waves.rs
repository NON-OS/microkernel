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
//! A head adapter in the waves: the runner of the drafter applies it to every
//! row of its logits, so the target keeps more of its proposals and needs
//! fewer waves, and its tokens and receipt are the ones it makes without.

use super::adapt::{examples, opened};
use super::engine::{ask, spec, ID};
use super::forward::Open;
use tide_abi::Receipt;
use tide_engine::adapt::{train::train, Head};
use tide_engine::engine::{Engine, Resident, Runner, SessionSpec, Submission};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

fn cx<'a>(store: &'a Whole, m: &'a Open) -> Ctx<'a> {
    Ctx { pool: &Serial, kernels: &SCALAR, store, cfg: &m.cfg, refs: &m.refs }
}

/// The receipt of the target, its waves and the proposals it kept, the drafter
/// running with `head`.
fn run(head: Option<&Head>) -> (Receipt, u64, u64) {
    let (target, drafter) = (opened(29), opened(11));
    let (store, dstore) = (Whole { file: &target.file }, Whole { file: &drafter.file });
    let mut t = Resident::new(cx(&store, &target));
    let mut d = Resident { head, ..Resident::new(cx(&dstore, &drafter)) };
    let mut e = Engine::new(target.cfg, ID);
    e.attach_draft(drafter.cfg, [9; 32], true).unwrap();
    let s = e.open_session(SessionSpec { draft_k: 4, ..spec(5) }).unwrap();
    let greedy = Submission { temperature_16: 0, top_k: 1, ..ask(&[50, 7, 21], 24) };
    let r = e.submit(s, greedy).unwrap();
    let mut waves = 0;
    while e.step(&mut t, Some(&mut d as &mut dyn Runner), 8).unwrap() > 0 {
        waves += 1;
    }
    (e.receipt(r).unwrap(), waves, e.status(0).drafted_accepted)
}

#[test]
fn an_adapted_drafter_saves_waves_and_changes_no_token() {
    let (drafter, target) = (opened(11), opened(29));
    let prompts: Vec<[u32; 3]> =
        (0..32u32).map(|i| [i % 64, (i * 7 + 3) % 64, (i * 13 + 5) % 64]).collect();
    let mut head = Head::new([3; 32], drafter.cfg.n_embd, drafter.cfg.n_vocab, 1);
    train(&mut head, &examples(&drafter, &target, &prompts), 8, 0.05);
    let (plain, waves, kept) = run(None);
    let (adapted, fewer, more) = run(Some(&head));
    println!("kept {kept} -> {more}, waves {waves} -> {fewer}");
    assert_eq!(adapted.output_sha256, plain.output_sha256, "the same tokens");
    assert_eq!(adapted, plain, "the same receipt");
    assert!(more > kept && fewer < waves, "kept {kept} -> {more}, waves {waves} -> {fewer}");
}
