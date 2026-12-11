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
//! Wave planning, exhaustively over small engines: every mix of up to
//! four sessions, each idle, interactive, or busy at wave or background
//! priority with a prompt of one or three tokens, at widths 0, 1, 2 and 5
//! and row budgets 0, 1, 2, 4 and 16. The real `chosen`, `fit` and
//! `plan_rows` run on each, and every busy wave session rides each wave
//! exactly once, background ones fill the width in session order, no
//! session is planned twice, the rows stay in the budget, and each rider
//! rows are its own tokens on its own slot from its first position.

use super::engine::{ask, spec, ID};
use super::forward::open;
use tide_abi::Priority;
use tide_engine::engine::Engine;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Idle,
    Interactive,
    Busy(Priority, usize),
}

const KINDS: [Kind; 6] = [
    Kind::Idle,
    Kind::Interactive,
    Kind::Busy(Priority::Wave, 1),
    Kind::Busy(Priority::Wave, 3),
    Kind::Busy(Priority::Background, 1),
    Kind::Busy(Priority::Background, 3),
];

fn engine(cfg: tide_engine::model::Config, kinds: &[Kind]) -> Engine {
    let mut e = Engine::new(cfg, ID);
    for (i, k) in kinds.iter().enumerate() {
        let priority = match k {
            Kind::Interactive => Priority::Interactive,
            Kind::Busy(p, _) => *p,
            Kind::Idle => Priority::Wave,
        };
        let s = e.open_session(tide_engine::engine::SessionSpec { priority, ..spec(i as u64) });
        let s = s.unwrap();
        let len = match k {
            Kind::Busy(_, n) => *n,
            Kind::Interactive => 2,
            Kind::Idle => 0,
        };
        if len > 0 {
            let input: Vec<u32> = (1..=len as u32).collect();
            e.submit(s, ask(&input, 4)).unwrap();
        }
    }
    e
}

fn check(e: &Engine, kinds: &[Kind], width: usize, budget: usize) {
    let busy = |p: Priority| -> Vec<usize> {
        (0..kinds.len()).filter(|&i| matches!(kinds[i], Kind::Busy(q, _) if q == p)).collect()
    };
    let (wave, background) = (busy(Priority::Wave), busy(Priority::Background));
    let chosen = e.chosen(width);
    let mut want: Vec<usize> = wave.clone();
    want.extend(background.iter().take(width.saturating_sub(wave.len())));
    want.sort_unstable();
    assert_eq!(chosen, want, "chosen {width}");
    let fitted = e.fit(&chosen, budget);
    assert!(fitted.iter().map(|f| f.0).eq(chosen.iter().copied().take(fitted.len())));
    let mut used = 0;
    for &(i, rows, whole) in &fitted {
        let Kind::Busy(_, need) = kinds[i] else { panic!("{i} is not busy") };
        assert!(rows >= 1 && rows <= need && whole == (rows == need));
        used += rows;
    }
    assert!(used <= budget);
    assert!(fitted.len() == chosen.len() || used == budget, "a session waits with room left");
    let plan = e.plan_rows(&fitted);
    assert!(plan.riders.iter().map(|r| r.0).eq(fitted.iter().map(|f| f.0)));
    assert_eq!(plan.rows.len(), used);
    let (mut at, mut slots) = (0, Vec::new());
    for (&(i, logits, written), &(_, rows, whole)) in plan.riders.iter().zip(&fitted) {
        assert_eq!(written, rows);
        let mine = &plan.rows[at..at + rows];
        assert!(mine.iter().enumerate().all(|(k, r)| r.slot == mine[0].slot && r.pos == k), "{i}");
        assert!(plan.tokens[at..at + rows].iter().enumerate().all(|(k, t)| *t == k as u32 + 1));
        assert_eq!(logits, whole as usize);
        slots.push(mine[0].slot);
        at += rows;
    }
    let mut distinct = slots.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), slots.len(), "two riders share a slot");
}

#[test]
fn every_waiting_session_planned_exactly_once() {
    let cfg = open("qwen3").cfg;
    let mut cases = 0;
    for n in 0..=4u32 {
        for code in 0..6usize.pow(n) {
            let kinds: Vec<Kind> = (0..n).map(|d| KINDS[code / 6usize.pow(d) % 6]).collect();
            let e = engine(cfg, &kinds);
            for width in [0, 1, 2, 5] {
                for budget in [0, 1, 2, 4, 16] {
                    check(&e, &kinds, width, budget);
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 1555 * 20);
}
