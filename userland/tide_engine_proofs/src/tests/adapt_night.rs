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
//! The night job in the engine: a target with a draft keeps its finished
//! answers as lessons; the drafter held runner learns from them and keeps
//! the adapter only when held-out acceptance rose; then the target keeps
//! more of the proposals of the drafter on prompts it never saw, making the
//! same tokens. The same lessons and seed give the same adapter.

use super::adapt::opened;
use super::engine::{ask, spec, ID};
use super::forward::Open;
use tide_abi::Receipt;
use tide_engine::adapt::Lesson;
use tide_engine::engine::{Engine, Held, Runner, SessionSpec, Submission};
use tide_engine::kernels::SCALAR;
use tide_engine::pool::Serial;

fn held(m: &Open) -> Held<Serial> {
    Held {
        pool: Serial,
        kernels: &SCALAR,
        file: m.file.clone(),
        cfg: m.cfg,
        refs: m.refs.clone(),
        head: None,
    }
}

/// Each prompt answered greedily, 12 tokens, the drafter proposing 4 a
/// wave: the receipts, the waves and the proposals kept.
fn answer(
    seed: u64,
    e: &mut Engine,
    t: &mut Held<Serial>,
    d: &mut Held<Serial>,
    prompts: &[[u32; 3]],
) -> (Vec<Receipt>, u64, u64) {
    let before = e.status(0);
    let mut receipts = Vec::new();
    for p in prompts {
        let s = e.open_session(SessionSpec { draft_k: 4, ..spec(seed) }).unwrap();
        let r = e.submit(s, Submission { temperature_16: 0, top_k: 1, ..ask(p, 12) }).unwrap();
        while e.step(t, Some(d as &mut dyn Runner), 8).unwrap() > 0 {}
        receipts.push(e.receipt(r).unwrap());
        e.close_session(s).unwrap();
    }
    let after = e.status(0);
    (receipts, after.waves - before.waves, after.drafted_accepted - before.drafted_accepted)
}

#[test]
fn a_night_on_the_target_s_answers_keeps_more_proposals() {
    let (target, drafter) = (opened(29), opened(11));
    let (mut t, mut d) = (held(&target), held(&drafter));
    let mut e = Engine::new(target.cfg, ID);
    e.attach_draft(drafter.cfg, [9; 32], true).unwrap();
    let prompts: Vec<[u32; 3]> =
        (0..40u32).map(|i| [i % 64, (i * 7 + 3) % 64, (i * 13 + 5) % 64]).collect();
    let (day, unseen) = prompts.split_at(32);
    answer(5, &mut e, &mut t, &mut d, day);
    let lessons: Vec<Lesson> = e.take_lessons();
    assert_eq!(lessons.len(), 32, "one lesson an answer");
    assert!(lessons.iter().all(|l| l.answer.len() == 12 && l.context.len() == 3));
    let (plain, waves, kept) = answer(6, &mut e, &mut t, &mut d, unseen);
    let n = d.learn(&lessons, 1, [9; 32]).unwrap();
    println!("held-out {} -> {} of {}; kept {kept}", n.before, n.after, n.held);
    assert!(n.after > n.before && n.kept.is_some(), "{n:?}");
    assert_eq!(
        (n.lessons, n.learned + n.held),
        (32, 32 * 12),
        "every answer token is a place it drafts"
    );
    let (adapted, fewer, more) = answer(7, &mut e, &mut t, &mut d, unseen);
    println!("unseen prompts: kept {kept} -> {more}, waves {waves} -> {fewer}");
    // A new seed each pass, or the memo of the engine answers the repeat; greedy
    // tokens do not depend on it.
    let out = |rs: &[Receipt]| rs.iter().map(|r| r.output_sha256).collect::<Vec<_>>();
    assert_eq!(out(&adapted), out(&plain), "the same tokens");
    assert!(more > kept && fewer < waves);
    let mut again = held(&drafter);
    assert_eq!(again.learn(&lessons, 1, [9; 32]).unwrap().kept, n.kept, "the same adapter");
}
