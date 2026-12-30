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
//! Interactive sessions ride their own lane: a wave leaves them alone, the
//! lane runs them between the layers of a wave, and they make the tokens they
//! would make as wave sessions.

use super::engine::{ask, spec, ID};
use super::forward::open;
use std::cell::{Cell, RefCell};
use tide_abi::{Priority, Receipt};
use tide_engine::engine::{Engine, Resident, SessionSpec};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

#[test]
fn a_chat_runs_between_the_layers_of_a_wave() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };

    // The chat tokens as a wave session would make them.
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(5)).unwrap();
    let r = e.submit(s, ask(&[30, 31, 32], 6)).unwrap();
    while e.step(&mut Resident::new(cx), None, 8).unwrap() > 0 {}
    let as_wave = e.receipt(r).unwrap();

    let chat = RefCell::new(Engine::new(m.cfg, ID));
    let c = chat
        .borrow_mut()
        .open_session(SessionSpec { priority: Priority::Interactive, ..spec(5) })
        .unwrap();
    let cr = chat.borrow_mut().submit(c, ask(&[30, 31, 32], 6)).unwrap();
    assert_eq!(
        chat.borrow_mut().step(&mut Resident::new(cx), None, 8).unwrap(),
        0,
        "a wave leaves it alone"
    );
    let (made, calls) = (Cell::new(0), Cell::new(0));
    let lane = || {
        calls.set(calls.get() + 1);
        made.set(
            made.get() + chat.borrow_mut().step_interactive(&mut Resident::new(cx), None).unwrap(),
        );
    };
    let mut agents = Engine::new(m.cfg, ID);
    let a = agents.open_session(spec(9)).unwrap();
    agents.submit(a, ask(&[1, 2, 3, 4], 4)).unwrap();
    let mut run = Resident { cx, between: Some(&lane), head: None };
    while agents.step(&mut run, None, 8).unwrap() > 0 {}
    assert_eq!(
        calls.get(),
        4 * m.cfg.n_layer,
        "once after each layer of each of the agents' four waves"
    );
    assert_eq!(made.get(), 6, "the chat finished inside the agents' waves, a token a layer");
    let as_chat: Receipt = chat.borrow().receipt(cr).unwrap();
    assert_eq!(as_chat, as_wave, "the lane changes when tokens come, not which");
}

/// The receipts of three sessions with long prompts, a wave carrying at
/// most `cap` rows, with a draft (the model itself) proposing 3 when asked.
fn capped(cap: usize, drafted: bool) -> Vec<Receipt> {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut e = Engine::new(m.cfg, ID);
    if drafted {
        e.attach_draft(m.cfg, [3; 32], true).unwrap();
    }
    e.set_rows_per_wave(cap);
    let asked: Vec<u64> = (0..3u32)
        .map(|k| {
            let s = e
                .open_session(SessionSpec { draft_k: 3 * drafted as u32, ..spec(k as u64) })
                .unwrap();
            let prompt: Vec<u32> = (0..9 + k).map(|t| (t * 7 + k) % 64).collect();
            e.submit(s, ask(&prompt, 5)).unwrap()
        })
        .collect();
    let mut draft = Resident::new(cx);
    loop {
        let d: Option<&mut dyn tide_engine::engine::Runner> =
            if drafted { Some(&mut draft) } else { None };
        let made = e.step(&mut Resident::new(cx), d, 8).unwrap();
        if let Some(wave) = e.take_wave() {
            assert!(wave.rows as usize <= cap, "{} rows in a {cap}-row wave", wave.rows);
        }
        if made == 0 && e.status(0).sessions_active == 0 {
            break;
        }
    }
    asked
        .iter()
        .map(|r| Receipt { draft_k: 0, draft_sha256: [0; 32], ..e.receipt(*r).unwrap() })
        .collect()
}

#[test]
fn a_long_prompt_spans_waves_and_changes_nothing() {
    let whole = capped(usize::MAX, false);
    for cap in [1, 4, 10] {
        assert_eq!(capped(cap, false), whole, "at most {cap} rows a wave");
        assert_eq!(capped(cap, true), whole, "at most {cap} rows a wave, drafted");
    }
}

/// The most rows any step of the lane of a chat carried, and the receipt
/// of its request: an interactive session asking `prompt`, its engine
/// capped at `cap` rows a wave when one is given.
fn chat(cap: Option<usize>, prompt: &[u32]) -> (Receipt, usize) {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut e = Engine::new(m.cfg, ID);
    if let Some(cap) = cap {
        e.set_rows_per_wave(cap);
    }
    let s = e.open_session(SessionSpec { priority: Priority::Interactive, ..spec(7) }).unwrap();
    let r = e.submit(s, ask(prompt, 4)).unwrap();
    let mut most = 0;
    loop {
        let made = e.step_interactive(&mut Resident::new(cx), None).unwrap();
        if let Some(wave) = e.take_wave() {
            most = most.max(wave.rows as usize);
        }
        if made == 0 && e.status(0).sessions_active == 0 {
            break;
        }
    }
    (e.receipt(r).unwrap(), most)
}

/// The rows of a wave are what its scratch is sized by, so a chat obeys
/// the cap a wave session does: its long prompt is written over several
/// steps of its lane, and it makes the tokens it makes in one.
#[test]
fn a_chat_writes_a_long_prompt_within_the_rows_of_a_wave() {
    let prompt: Vec<u32> = (0..12u32).map(|t| (t * 5 + 1) % 64).collect();
    let (whole, rows) = chat(Some(usize::MAX), &prompt);
    assert_eq!(rows, prompt.len(), "uncapped, the prompt goes in one step");
    for cap in [1, 4, 5] {
        let (capped, most) = chat(Some(cap), &prompt);
        assert!(most <= cap, "{most} rows in a step of a {cap}-row lane");
        assert_eq!(capped, whole, "at most {cap} rows a step");
    }
}

/// An engine caps its waves from the start: no request, however long its
/// prompt, sizes the scratch of a wave past WAVE_ROWS rows.
#[test]
fn an_engine_caps_the_rows_of_a_wave_from_the_start() {
    let m = open("qwen3");
    let e = Engine::new(m.cfg, ID);
    assert_eq!(e.rows_per_wave(), tide_engine::engine::WAVE_ROWS);
    const { assert!(tide_engine::engine::WAVE_ROWS < usize::MAX) };
}
